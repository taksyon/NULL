//! What the airways look like (airways.rs says where they are).
//!
//! Sheet metal in sections with flanges, rivets and rust below the joints, hung on
//! rods. Whatever a hand or boot can hold on to is worn bright, and the openings
//! have a warning stripe and a strip of light, so that they can be found in the dark.
use super::*;
use crate::airways::{self, Part, Riser, Tunnel, HALF, ROOM};
use crate::level::{DECK, FLOOR};
use fittings::{skin::*, Builder, Paint};

const FLANGE: Paint = Paint(PLATE, 0x5d6266, 0.8);
/// Polished by many hands.
const WORN: Paint = Paint(PLATE, 0xa39d90, 0.5);
const RUST: Paint = Paint(PLATE, 0x4d3020, 1.3);
const BLACK: Paint = Paint(PLATE, 0x17181a, 1.);
const YELLOW: Paint = Paint(PLATE, 0xa87c1c, 1.);
const LIGHT: u32 = 0xffa640;

fn sheet(y: f32, seed: i32) -> Paint {
    // Bare zinc would not live long below the street, so somebody has painted it, once.
    if fittings::storey(y) < 0 {
        return Paint(PLATE, [0x474b42, 0x3f433b, 0x4e4b40][(rand(seed) * 2.99) as usize], 0.95);
    }
    // The labs keep theirs clean. Elsewhere no two sheets have aged the same way.
    let tints = if fittings::storey(y) == 2 { [0xa3abb1, 0x98a1a7, 0xadb6bc] } else { [0xa3a096, 0x8f8f88, 0xaea695] };
    Paint(PLATE, tints[(rand(seed) * 2.99) as usize], ZINC)
}

pub(super) fn build(b: &mut Builder) {
    for (i, p) in airways::pieces().iter().enumerate() {
        match p.part {
            Part::Sheet => {
                let size = p.high - p.low;
                if size.1 > 2. {
                    // A tall side is made of sheets one above the other.
                    let n = (size.1 / 1.25).round() as i32;
                    for k in 0..n {
                        let (a, c) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
                        let low = V(p.low.0, p.low.1 + size.1 * a, p.low.2);
                        let high = V(p.high.0, p.low.1 + size.1 * c, p.high.2);
                        b.slab(low, high, sheet(low.1, i as i32 * 31 + k));
                    }
                } else {
                    b.slab(p.low, p.high, sheet(p.low.1, i as i32 * 31));
                }
            }
            Part::Ledge(way) => {
                b.slab(p.low, p.high, Paint(TREAD, 0x565a5c, 0.9));
                let lip = if way > 0. { p.high.0 } else { p.low.0 };
                let mid = (p.low + p.high) * 0.5;
                // Bent down at the front, and worn there.
                b.brick(V(lip - way * 0.012, p.high.1 - 0.045, mid.2), V(0.03, 0.1, p.high.2 - p.low.2 - 0.02), WORN);
                b.brick(V(lip - way * 0.06, p.low.1 - 0.008, mid.2), V(0.03, 0.02, 0.5), Paint(FLARE, LIGHT, 0.5));
            }
            Part::Bar => b.slab(p.low, p.high, WORN),
            Part::Post => b.slab(p.low, p.high, FLANGE),
        }
    }
    airways::RISERS.iter().for_each(|r| riser(b, r));
    airways::TUNNELS.iter().for_each(|t| tunnel(b, t));
}

/// Black and yellow, from `a` along `way`, `long` metres, `size` high and thick.
fn stripes(b: &mut Builder, a: V, way: V, long: f32, size: V) {
    let n = (long / 0.13).round().max(1.) as i32;
    let step = long / n as f32;
    for i in 0..n {
        let p = a + way * (step * i as f32);
        b.slab(p, p + way * step + size, if i % 2 == 0 { YELLOW } else { BLACK });
    }
}

fn riser(b: &mut Builder, r: &Riser) {
    let ((x0, x1), (z0, z1), (low, high)) = (r.x, r.z, r.span());
    // Rings around the joints, where nothing opens.
    let n = ((high - low) / 1.25).round() as i32;
    for i in 1..n {
        let y = low + (high - low) * i as f32 / n as f32;
        let open = |side: f32| r.openings(side).iter().any(|(a, c)| y > a - 0.1 && y < c + 0.1);
        if FLOOR.iter().any(|f| y > f - 0.5 && y < f + 0.05) {
            continue;
        }
        for (side, z) in [(-1., z0 - 0.03), (1., z1)] {
            if open(side) || r.cage && side != r.hatch {
                continue;
            }
            b.slab(V(x0, y - 0.03, z), V(x1, y + 0.03, z + 0.03), FLANGE);
            for k in 0..8 {
                let x = x0 + 0.1 + (x1 - x0 - 0.2) * k as f32 / 7.;
                b.brick(V(x, y, z + 0.015 + side * 0.018), V(0.022, 0.022, 0.012), WORN);
            }
            // Water stands on the joints and runs down from there.
            for k in 0..3 {
                let luck = |j: i32| rand(i * 53 + k * 7 + j + (x0 * 10.) as i32);
                let (x, tall, wide) = (x0 + 0.1 + (x1 - x0 - 0.3) * luck(0), 0.12 + 0.4 * luck(1), 0.02 + 0.07 * luck(2));
                let z = if side < 0. { z0 - 0.006 } else { z1 };
                b.slab(V(x, y - 0.03 - tall, z), V(x + wide, y - 0.03, z + 0.006), RUST);
            }
        }
        b.slab(V(x1, y - 0.03, z0), V(x1 + 0.03, y + 0.03, z1), FLANGE);
        if x0 > -17. {
            b.slab(V(x0 - 0.03, y - 0.03, z0), V(x0, y + 0.03, z1), FLANGE);
        }
    }
    // The doorways and hatches.
    for (side, z) in [(-1., z0 - 0.025), (1., z1)] {
        let out = V(0., 0., 0.025);
        for (from, to) in r.openings(side) {
            let door = to - from > 1.5;
            stripes(b, V(x0, to, z), X, x1 - x0, out + Y * 0.09);
            b.slab(V(x0 + 0.1, to - 0.03, z), V(x1 - 0.1, to - 0.005, z + 0.025), Paint(FLARE, LIGHT, 0.8));
            for x in [x0, x1 - 0.05] {
                b.slab(V(x, from, z), V(x + 0.05, to, z + 0.025), if door { YELLOW } else { WORN });
            }
            if !door {
                b.slab(V(x0, from - 0.05, z), V(x1, from, z + 0.025), WORN);
            }
        }
    }
}

fn tunnel(b: &mut Builder, t: &Tunnel) {
    let (y, long) = (t.floor(), t.section());
    let (z0, z1, top) = (t.z - HALF, t.z + HALF, y + ROOM + 0.04);
    let ceiling = FLOOR[t.storey] + if t.storey == 0 { 4.3 } else { 4.6 };
    let plan: Vec<char> = t.plan.chars().collect();
    for i in 0..=plan.len() {
        // A flange around every joint. Those at the ends are worn bright.
        let end = i == 0 || i == plan.len();
        let x = (t.x.0 + long * i as f32).clamp(t.x.0 + 0.025, t.x.1 - 0.025);
        let paint = if end { WORN } else { FLANGE };
        let (a, c) = (x - 0.025, x + 0.025);
        b.slab(V(a, y - 0.075, z0 - 0.035), V(c, y - 0.04, z1 + 0.035), paint);
        b.slab(V(a, top, z0 - 0.035), V(c, top + 0.035, z1 + 0.035), paint);
        for (p, q) in [(z0 - 0.035, z0), (z1, z1 + 0.035)] {
            b.slab(V(a, y - 0.04, p), V(c, top, q), paint);
        }
        // The same joint on the inside: a flat strip that the hands feel in the dark.
        if !end {
            for (p, q) in [(z0 + 0.04, z0 + 0.05), (z1 - 0.05, z1 - 0.04)] {
                b.slab(V(a - 0.02, y + 0.001, p), V(c + 0.02, y + ROOM, q), WORN);
            }
            b.slab(V(a - 0.02, y + ROOM - 0.01, z0 + 0.05), V(c + 0.02, y + ROOM, z1 - 0.05), WORN);
        }
        for z in [z0 - 0.02, z1 + 0.02] {
            b.rod(V(x, y - 0.06, z), V(x, ceiling, z), 0.01, PLATE, 0x3b4149);
            for k in 0..5 {
                b.brick(V(x + 0.034, y + 0.1 + 0.23 * k as f32, z), V(0.014, 0.022, 0.022), WORN);
            }
        }
        // Rust from the joint down the side, longest at the bottom.
        for (k, z) in [z0 - 0.006, z1].into_iter().enumerate() {
            let luck = |j: i32| rand(i as i32 * 41 + j + k as i32 * 97 + (t.z * 10.) as i32 + t.storey as i32 * 1009);
            if plan.get(i) != Some(&'w') && i < plan.len() {
                let (x, tall) = (x + 0.03 + 0.1 * luck(0), 0.2 + 0.6 * luck(1));
                b.slab(V(x, y, z), V(x + 0.03 + 0.08 * luck(2), y + tall, z + 0.006), RUST);
            }
        }
    }
    for (i, what) in plan.iter().enumerate() {
        let (a, c) = (t.x.0 + long * i as f32 + 0.03, t.x.0 + long * (i + 1) as f32 - 0.03);
        // Every closed side is folded from corner to corner, so that it does not boom.
        // This is what tells sheet metal from a slab of concrete.
        if *what != 'w' {
            for z in [z0 - 0.001, z1 + 0.001] {
                b.rod(V(a, y + 0.02, z), V(c, y + ROOM, z), 0.009, PLATE, 0xb4aea0);
                b.rod(V(a, y + ROOM, z), V(c, y + 0.02, z), 0.009, PLATE, 0xb4aea0);
            }
        }
        // The lower edges are rolled over and catch the light of the lamps.
        for z in [z0 - 0.018, z1 - 0.012] {
            b.slab(V(a, y - 0.05, z), V(c, y - 0.012, z + 0.03), WORN);
        }
        match what {
            'o' => {
                // Stripes around the way down, on the edges that are seen from below.
                stripes(b, V(a, y - 0.075, z0 + 0.33), X, c - a, V(0., 0.035, 0.05));
                stripes(b, V(a, y - 0.075, z1 - 0.05), X, c - a, V(0., 0.035, 0.05));
                b.slab(V(a + 0.2, y - 0.03, z0 + 0.36), V(c - 0.2, y - 0.01, z0 + 0.375), Paint(FLARE, LIGHT, 0.6));
            }
            'w' => {
                for z in [z0 - 0.01, z1 - 0.05] {
                    b.slab(V(a, y + 0.24, z), V(c, y + 0.265, z + 0.06), WORN);
                }
            }
            _ => {}
        }
    }
    // A bundle of cable along the top edge, and a sign of light at both ends.
    b.rod(V(t.x.0, top + 0.03, z1 - 0.1), V(t.x.1, top + 0.03, z1 - 0.1), 0.022, PLATE, 0x15171a);
    b.rod(V(t.x.0, top + 0.03, z1 - 0.16), V(t.x.1, top + 0.03, z1 - 0.16), 0.016, PLATE, 0x5a2a20);
    // The way in is framed in yellow and black, to be seen from the far end of the hall.
    for (x, way) in [(t.x.0, -1.), (t.x.1, 1.)] {
        let x = if way < 0. { x - 0.012 } else { x };
        for z in [z0 - 0.035, z1 - 0.035] {
            stripes(b, V(x, y - 0.075, z), Y, ROOM + 0.15, V(0.012, 0., 0.07));
        }
        stripes(b, V(x, y - 0.075, z0 + 0.035), Z, 2. * HALF - 0.07, V(0.012, 0.07, 0.));
    }
    for x in [t.x.0 + 0.06, t.x.1 - 0.06] {
        b.brick(V(x, y + ROOM - 0.02, t.z), V(0.03, 0.02, 0.9), Paint(FLARE, LIGHT, 0.6));
    }
    debug_assert!(y - FLOOR[t.storey] == DECK || (y - FLOOR[t.storey] - DECK).abs() < 0.01);
}

/// The upper edges of an ordinary duct: rubbed bright by those who went before, with a
/// small amber mark every few metres. From the floor this says: up here.
pub(super) fn edges(b: &mut Builder, low: V, high: V, along: V, across: V) {
    let (long, wide) = ((high - low).dot(along), (high - low).dot(across));
    let n = (long / 4.5).ceil().max(1.) as i32;
    for side in [0., wide - 0.03] {
        let from = V(low.0, high.1 - 0.045, low.2) + across * side;
        b.slab(from, from + along * long + across * 0.03 + Y * 0.043, WORN);
        // Just in front of the edge, on the side that is seen from the room.
        let out = if side == 0. { -0.006 } else { 0.03 };
        for i in 0..n {
            let p = from + along * (long * (i as f32 + 0.5) / n as f32 - 0.09) + across * out;
            b.slab(p + Y * 0.008, p + along * 0.18 + across * 0.006 + Y * 0.03, Paint(FLARE, LIGHT, 0.5));
        }
    }
}

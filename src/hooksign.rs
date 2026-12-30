//! The sign of the grapple beside the crosshair: does the claw reach that, and what comes
//! of it? It asks the same rules that decide after the shot (grapple.rs), so it never lies.
//! For a shot past everything it shows where the claw is going to fall (stray.rs).
use super::*;
use crate::grapple::{Catch, Phase, Prospect};

/// A hook drawn with three strokes, open for something to hold on to.
unsafe fn jaws(x: f32, y: f32, r: f32, open: f32, c: u32, a: f32) {
    for k in 0..3 {
        let turn = k as f32 / 3. * std::f32::consts::TAU;
        let (s, k) = turn.sin_cos();
        // A short stroke out from the crosshair and a bent tip.
        let (near, far) = (r + open, r + open + 7.);
        let (p, q) = (V(x + s * far, y - k * far, 0.), V(x + s * near, y - k * near, 0.));
        let side = V(k, s, 0.);
        color(c, a);
        for v in [p + side * 1.1, p - side * 1.1, q - side * 0.8, q + side * 0.8] {
            vertex(v);
        }
        for v in [p + side * 1.1, p + side * 6. - V(s, -k, 0.) * 4.5, p + side * 5. - V(s, -k, 0.) * 6., p - side * 1.1] {
            vertex(v);
        }
    }
}

pub(super) unsafe fn sign(g: &Game, set: &Settings, lens: &Lens) {
    let busy = g.carry.is_some() || g.held.is_some() || g.grab.is_some() || g.haul.is_some() || g.pounce.is_some() || g.aim || g.at_play() || g.staged() || g.slays();
    if g.round != HOOK || busy || g.engrossed() {
        return;
    }
    let (x, y) = (lens.width / 2., 360.);
    let l = &g.grapple;
    match l.phase {
        Phase::Idle => {}
        // What the keys do now.
        Phase::Pull => return plate(x, 470., &set.keys.spell("[JUMP]  /  LEAP      [CROUCH]  /  LET GO"), 1.5, 0xa9c6d4),
        Phase::Hang => return plate(x, 470., &set.keys.spell("[FORWARD] [BACK]  /  UP AND DOWN      [JUMP]  /  LEAP      [CROUCH]  /  LET GO"), 1.5, 0xa9c6d4),
        Phase::Fall if l.stray.lies == 0. => {
            if let Some(at) = l.stray.goal {
                drop_mark(at, lens, 0.62);
            }
            return if l.stray.spent { plate(x, 470., &set.keys.spell("[FIRE]  /  CALL IT BACK"), 1.5, 0xa9c6d4) };
        }
        _ => return,
    }
    if g.ammo[HOOK] <= 0 {
        return;
    }
    let p = forecast(g);
    let c = if p.good() { ICE } else { 0x8fa0ae };
    // Closed on what the crosshair is on, and wide open for something farther down.
    let (a, open) = if p.falls { (0.62, 7.) } else if p.good() { (0.95, 0.) } else { (0.45, 7.) };
    jaws(x, y, 15., open, c, a);
    // Two short lines to the right of the crosshair, out of the way of every prompt.
    let words = match p.what {
        Catch::Loot => format!("FETCH {}", g.loot.get(p.index).map_or("IT", |l| name(l.item))),
        _ => p.words().to_string(),
    };
    let far = if p.far < 98. { format!("{:.0} M", p.far) } else { String::new() };
    let glass = if p.good() && p.glass { "  /  BREAKS THE GLASS" } else { "" };
    // On a dark ground, for bright walls.
    let below = if p.falls { format!("THE CLAW FALLS  /  {far}{glass}") } else { format!("{far}{glass}") };
    if p.falls {
        drop_mark(p.at, lens, a);
    }
    let wide = measure(&words, 1.6).max(measure(&below, 1.4)) + 16.;
    rect(x + 36., y - 18., wide, 35., INK, if p.good() { 0.62 } else { 0.38 });
    rect(x + 36., y - 18., 2., 35., c, a);
    text(x + 45., y - 13., &words, 1.6, if p.good() { WHITE } else { c });
    text(x + 45., y + 3., &below, 1.4, if glass.is_empty() { c } else { GOLD });
    // Where the way leads across an edge.
    if let Some(edge) = p.over {
        let (ex, ey, ahead) = lens.at(edge.at);
        if ahead && (60. ..lens.width - 60.).contains(&ex) && (90. ..600.).contains(&ey) {
            for s in [-1., 1.] {
                color(ICE, 0.9);
                for v in [V(ex, ey - 9., 0.), V(ex + s * 9., ey, 0.), V(ex + s * 9., ey + 2.5, 0.), V(ex, ey - 6.5, 0.)] {
                    vertex(v);
                }
            }
        }
    }
}
/// What a shot would do. To let a claw fall in advance takes most of a millisecond, so for a
/// miss the answer is good for a thirtieth of a second. The mark stands in the world and
/// not on the screen, and nobody sees that it follows a little later.
fn forecast(g: &Game) -> Prospect {
    thread_local!(static LAST: std::cell::RefCell<Option<(u32, V, V, Prospect)>> = const { std::cell::RefCell::new(None) });
    let (d, at) = (g.dir(), g.b.p);
    LAST.with_borrow_mut(|last| {
        let hits = g.at_once();
        if !g.would_fall(&hits) {
            return hits;
        }
        if let Some((beat, way, from, p)) = last {
            if g.beat.wrapping_sub(*beat) < 4 && way.dot(d) > 0.995 && (*from - at).len() < 0.3 {
                return *p;
            }
        }
        let p = g.prospect();
        *last = Some((g.beat, d, at, p));
        p
    })
}
/// Where the claw is going to land: a ring that lies there, with a hook above it.
unsafe fn drop_mark(at: V, lens: &Lens, a: f32) {
    let (x, y, ahead) = lens.at(at);
    let seen = ahead && (30. ..lens.width - 30.).contains(&x) && (40. ..690.).contains(&y);
    if !seen {
        // Below the picture: an arrow at its border says which way.
        if ahead && (30. ..lens.width - 30.).contains(&x) && y > 0. {
            color(ICE, 0.7);
            for v in [V(x - 8., 640., 0.), V(x, 650., 0.), V(x, 654., 0.), V(x - 8., 644., 0.), V(x + 8., 640., 0.), V(x, 650., 0.), V(x, 654., 0.), V(x + 8., 644., 0.)] {
                vertex(v);
            }
        }
        return;
    }
    // Four pieces of a flat ring, drawn dark first so that it shows on the wet street, too.
    for (wide, c, a) in [(3.4, INK, 0.55), (1.6, ICE, a + 0.3)] {
        color(c, a);
        for k in 0..32 {
            if k % 8 > 5 {
                continue;
            }
            let p = |k: i32, r: f32| {
                let (s, c) = (k as f32 / 32. * std::f32::consts::TAU + 0.6).sin_cos();
                V(x + s * r, y + c * r * 0.45, 0.)
            };
            for v in [p(k, 11. - wide * 0.5), p(k + 1, 11. - wide * 0.5), p(k + 1, 11. + wide * 0.5), p(k, 11. + wide * 0.5)] {
                vertex(v);
            }
        }
        for v in [V(x - wide * 0.4, y - 17., 0.), V(x + wide * 0.4, y - 17., 0.), V(x + wide * 0.4, y - 1., 0.), V(x - wide * 0.4, y - 1., 0.)] {
            vertex(v);
        }
    }
}
/// What lies there, in one word.
fn name(item: Item) -> &'static str {
    match item {
        Item::Credits => "CREDITS",
        Item::Intel => "INTEL",
        Item::Supplies => "SUPPLIES",
        Item::Shard => "SHARD",
        Item::Card => "CARD",
        Item::Cell => "CELL",
        Item::Ammo => "ROUNDS",
        Item::Evidence => "EVIDENCE",
        Item::Note => "NOTE",
        Item::Blueprint => "BLUEPRINT",
        Item::Pass => "PASS",
    }
}

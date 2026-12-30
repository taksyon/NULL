//! The sign of the grapple beside the crosshair: does the claw reach that, and what comes
//! of it? It asks the same rules that decide after the shot (grapple.rs), so it never lies.
use super::*;
use crate::grapple::{Catch, Phase};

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
    let busy = g.carry.is_some() || g.held.is_some() || g.grab.is_some() || g.haul.is_some() || g.pounce.is_some() || g.aim || g.staged() || g.slays();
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
        _ => return,
    }
    if g.ammo[HOOK] <= 0 {
        return;
    }
    let p = g.prospect();
    let c = if p.good() { ICE } else { 0x8fa0ae };
    let (a, open) = if p.good() { (0.95, 0.) } else { (0.45, 7.) };
    jaws(x, y, 15., open, c, a);
    // Two short lines to the right of the crosshair, out of the way of every prompt.
    let words = match p.what {
        Catch::Loot => format!("FETCH {}", g.loot.get(p.index).map_or("IT", |l| name(l.item))),
        _ => p.words().to_string(),
    };
    let far = if p.far < 98. { format!("{:.0} M", p.far) } else { String::new() };
    let glass = if p.good() && p.glass { "  /  BREAKS THE GLASS" } else { "" };
    // On a dark ground, for bright walls.
    let below = format!("{far}{glass}");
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

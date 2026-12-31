//! What the lens in the mask writes on the picture: the crosshair of the launcher in its
//! middle, how many metres away that is, which round is loaded, how many times closer
//! everything looks, and who stands there. The lens itself is drawn by oculus.rs.
//!
//! The crosshair never lies, because it asks the same question as the shot (`sighted` in
//! optic.rs), and every round flies straight. Only the claw of the grapple falls once its line
//! has run out. For that hooksign.rs draws its jaws here, and a mark where it will lie.
//!
//! It names only somebody who stands in plain sight in the middle of the picture. Finding
//! people behind walls remains the business of Ghostwire.
use super::*;
use crate::optic::STEPS;

/// Radius on the screen of 720 lines.
const RADIUS: f32 = 360. * 1.10;

/// What the mask calls them, by what they wear and carry.
fn kind(g: &Guard) -> &'static str {
    match g.role {
        _ if !g.up() => "DOWN",
        Role::Voss => "VOSS",
        Role::Guard => "GUARD",
        Role::Enforcer => "ENFORCER",
        Role::Marksman => "MARKSMAN",
        Role::Technician => "TECHNICIAN",
        Role::Warden => "WARDEN",
        Role::Drone => "DRONE",
        Role::Turret => "TURRET",
        Role::Subject => "SUBJECT",
        Role::Hunter => "HUNTER",
        Role::Protector => "PROTECTOR",
        Role::Scientist | Role::Civilian => "UNARMED",
    }
}

/// How far the loaded round reaches.
fn range(g: &Game) -> f32 {
    if g.round == ARC { crate::arc::REACH } else { 80. }
}

/// A fine line with a dark edge, so that it can be seen against a lamp and against the night.
unsafe fn hair(x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) {
    rect(x - 1., y - 1., w + 2., h + 2., INK, 0.5 * a);
    rect(x, y, w, h, c, a);
}

/// The crosshair in the lens. `who` says whether somebody is under it, and whether they are
/// armed.
unsafe fn reticle(g: &Game, (x, y): (f32, f32), far: f32, who: Option<bool>, small: bool, on: f32) {
    let tint = ROUND_COLORS[g.round];
    let empty = g.ammo[g.round] <= 0;
    let reaches = far < range(g) && !empty;
    let c = match who {
        Some(true) => GOLD,
        Some(false) => ICE,
        None => WHITE,
    };
    let a = on * if reaches { 0.95 } else { 0.45 };
    let gap = 13.;
    let claw = g.round == HOOK;
    if !claw {
        for s in [-1., 1.] {
            let from = if s > 0. { x + gap } else { x - gap - 46. };
            hair(from, y - 0.6, 46., 1.2, c, a);
            hair(x + s * (gap + 22.) - 0.6, y - 4., 1.2, 8., c, a);
        }
        // The post below is the stronger one, as the eye expects it from a scope.
        hair(x - 0.6, y - gap - 24., 1.2, 24., c, a);
        hair(x - 1., y + gap, 2., 46., c, a);
    }
    if who.is_some() && small && !claw {
        // Somebody so far away that a frame of their size would lie on the point: a fixed one.
        for (sx, sy) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            let (px, py) = (x + sx * 16., y + sy * 16.);
            hair(px.min(px - sx * 6.), py - 0.75, 6., 1.5, c, a);
            hair(px - 0.75, py.min(py - sy * 6.), 1.5, 6., c, a);
        }
    }
    // The point itself, in the colour of the round. That is where it goes.
    diamond(x, y, 4.4, INK, 0.75 * on);
    diamond(x, y, 3., if empty { RED } else { tint }, on);
    // What is loaded, below on the left, and how far it is, on the right.
    let name = format!("{} {:02}", AMMO[g.round], g.ammo[g.round]);
    let wide = measure(&name, 1.6);
    rect(x - 28. - wide, y + 24., wide + 14., 20., INK, 0.5 * on);
    rect(x - 16., y + 24., 2., 20., if empty { RED } else { tint }, on);
    text(x - 22. - wide, y + 28., &name, 1.6, fade(if empty { RED } else { WHITE }, on));
    if claw {
        return;
    }
    let metres = if far < range(g) { format!("{far:.1} M") } else { "OUT OF RANGE".to_string() };
    rect(x + 14., y + 24., measure(&metres, 1.6) + 14., 20., INK, 0.5 * on);
    text(x + 22., y + 28., &metres, 1.6, fade(if far < range(g) { c } else { 0xa9b9c9 }, on));
}

pub(super) unsafe fn dial(g: &Game, lens: &Lens) {
    let on = ((g.optic - 0.6) / 0.4).clamp(0., 1.);
    if on <= 0. {
        return;
    }
    let (x, y) = (lens.width / 2., 360.);
    let power = g.oculus.power();
    // The scale: a mark for every step along the lower right of the glass, further apart
    // where the glass has further to go.
    let angle = |power: f32| (54. - 36. * power.log2() / 3.) * std::f32::consts::PI / 180.;
    let place = |a: f32, r: f32| V(x + a.cos() * r, y + a.sin() * r, 0.);
    let stroke = |a: f32, r: (f32, f32), half: f32, c: u32, alpha: f32| {
        let side = V(-a.sin(), a.cos(), 0.) * half;
        color(c, alpha * on);
        for v in [place(a, r.0) - side, place(a, r.0) + side, place(a, r.1) + side, place(a, r.1) - side] {
            vertex(v);
        }
    };
    let r = RADIUS - 20.;
    // A thin line that carries them.
    for i in 0..24 {
        let (a, b) = (angle(1.) + (angle(8.) - angle(1.)) * i as f32 / 24., angle(1.) + (angle(8.) - angle(1.)) * (i + 1) as f32 / 24.);
        color(ICE, 0.35 * on);
        for v in [place(a, r), place(b, r), place(b, r + 1.2), place(a, r + 1.2)] {
            vertex(v);
        }
    }
    for (i, step) in STEPS.iter().enumerate() {
        let passed = *step <= power + 0.02;
        let whole = matches!(i, 0 | 2 | 4 | 7);
        stroke(angle(*step), (r - if whole { 10. } else { 6. }, r), 0.8, ICE, if passed { 0.95 } else { 0.45 });
    }
    // Where the glass is now.
    let a = angle(power);
    stroke(a, (r + 3., r + 12.), 1.6, GOLD, 1.);
    // The numbers, inside the scale.
    let at = place((angle(1.) + angle(8.)) * 0.5, r - 92.);
    let (far, who) = g.sighted();
    let words = format!("{power:.1}X");
    rect(at.0 - 10., at.1 - 22., measure(&words, 2.6) + 18., 34., INK, 0.46 * on);
    text(at.0, at.1 - 16., &words, 2.6, fade(WHITE, on));
    // Four corners around whoever stands in the middle.
    let mut small = false;
    if let Some(i) = who {
        let b = &g.guards[i];
        let (mid, half) = (b.b.p + Y * b.size().1, b.size().1);
        let (cx, cy, ahead) = lens.at(mid);
        let (_, top, _) = lens.at(mid + Y * half);
        let tall = (cy - top).abs().clamp(16., 250.);
        if ahead {
            let armed = armed(b);
            let c = if armed { GOLD } else { ICE };
            let w = (tall * 0.52).max(14.);
            small = tall < 44.;
            for (sx, sy) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].into_iter().filter(|_| !small) {
                let (px, py) = (cx + sx * w, cy + sy * tall);
                rect(px.min(px - sx * 9.), py - 0.6, 9., 1.2, c, 0.8 * on);
                rect(px - 0.6, py.min(py - sy * 9.), 1.2, 9., c, 0.8 * on);
            }
            let label = format!("{}{}", kind(b), if armed { "  /  ARMED" } else { "" });
            let (lx, ly) = ((cx + w + 10.).max(x + 24.), (cy - tall.min(210.)).min(y - 34.));
            rect(lx - 6., ly - 4., measure(&label, 1.4) + 12., 18., INK, 0.5 * on);
            text(lx, ly, &label, 1.4, fade(c, on));
        }
    }
    reticle(g, (x, y), far, who.map(|i| armed(&g.guards[i])), small, on);
}
fn armed(b: &Guard) -> bool {
    b.up() && b.hostile() && !matches!(b.role, Role::Scientist | Role::Civilian | Role::Voss)
}
/// Letters have no transparency of their own, so they come out of the dark.
fn fade(c: u32, on: f32) -> u32 {
    let part = |s: u32| (((c >> s & 255) as f32 * (0.25 + 0.75 * on)) as u32) << s;
    part(16) | part(8) | part(0)
}

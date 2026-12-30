//! The numbers beside the lens in the mask: how many times closer, how many metres away,
//! and who that is. The lens itself is drawn by oculus.rs.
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
    let below = if far < 90. { format!("{far:.1} M") } else { "OUT OF RANGE".to_string() };
    let wide = measure(&words, 2.6).max(measure(&below, 1.6)) + 18.;
    rect(at.0 - 10., at.1 - 22., wide, 52., INK, 0.46 * on);
    text(at.0, at.1 - 16., &words, 2.6, fade(WHITE, on));
    text(at.0, at.1 + 12., &below, 1.6, fade(ICE, on));
    // Four corners around whoever stands in the middle.
    if let Some(i) = who {
        let b = &g.guards[i];
        let (mid, half) = (b.b.p + Y * b.size().1, b.size().1);
        let (cx, cy, ahead) = lens.at(mid);
        let (_, top, _) = lens.at(mid + Y * half);
        let tall = (cy - top).abs().clamp(16., 250.);
        if ahead {
            let armed = b.up() && b.hostile() && !matches!(b.role, Role::Scientist | Role::Civilian | Role::Voss);
            let c = if armed { GOLD } else { ICE };
            let w = (tall * 0.52).max(14.);
            for (sx, sy) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                let (px, py) = (cx + sx * w, cy + sy * tall);
                rect(px.min(px - sx * 9.), py - 0.6, 9., 1.2, c, 0.8 * on);
                rect(px - 0.6, py.min(py - sy * 9.), 1.2, 9., c, 0.8 * on);
            }
            let label = format!("{}{}", kind(b), if armed { "  /  ARMED" } else { "" });
            let (lx, ly) = (cx + w + 10., cy - tall.min(210.));
            rect(lx - 6., ly - 4., measure(&label, 1.4) + 12., 18., INK, 0.5 * on);
            text(lx, ly, &label, 1.4, fade(c, on));
        }
    }
}
/// Letters have no transparency of their own, so they come out of the dark.
fn fade(c: u32, on: f32) -> u32 {
    let part = |s: u32| (((c >> s & 255) as f32 * (0.25 + 0.75 * on)) as u32) << s;
    part(16) | part(8) | part(0)
}

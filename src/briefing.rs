//! A small card with the most important keys. It slides in from the right a moment
//! after a mission has begun and leaves again on its own. The names come from the
//! player's own settings, so it is right even after keys were moved.
use super::*;

/// The card is there between these seconds of a mission. A loaded game is past them.
const SHOWN: (f32, f32) = (2.5, 24.);
/// Seconds it takes to slide in or out.
const SLIDE: f32 = 0.5;
/// How far its left side is from the edge of the screen, and its first line.
const PLACE: (f32, f32) = (322., 108.);
const STEP: f32 = 19.;

/// What to press, written like in keys.rs, and what it does.
const CARD: [(&str, &str); 13] = [
    ("[CROUCH]", "CROUCH, STAND UP"),
    ("[LEAN LEFT]  [LEAN RIGHT]", "LEAN"),
    ("[USE]", "USE, TAKE, CARRY"),
    ("[SPRINT]+WHEEL", "LOOK CLOSER"),
    ("[FIRE]", "FIRE LAUNCHER"),
    ("[BLADE]", "BLADE"),
    ("[SUBDUE]", "SUBDUE FROM BEHIND"),
    ("[AIM GLITCH]", "AIM GLITCH"),
    ("[OVERCLOCK, MOUSE]", "SLOW TIME"),
    ("[GHOSTWIRE, MOUSE]", "HACK"),
    ("[IMPULSE, MOUSE]", "PUSH"),
    ("[BLACKOUT, MOUSE]", "FADE FROM SIGHT"),
    ("ESC", "ALL KEYS, OPTIONS"),
];

/// How much of the card is on the screen, 0 to 1.
fn presence(clock: f32) -> f32 {
    let t = ((clock - SHOWN.0).min(SHOWN.1 - clock) / SLIDE).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub(super) unsafe fn card(g: &Game, set: &Settings, width: f32) {
    // It makes room for the lens, whose scale stands in the same place.
    let there = presence(g.clock) * (1. - g.optic.clamp(0., 1.));
    // In a document, a fight or a camera there are more important things to see.
    if there <= 0. || g.alarm > 0. {
        return;
    }
    let x = width - PLACE.0 * there;
    let rows = CARD.len() as f32;
    let (top, high) = (PLACE.1 - 40., rows * STEP + 50.);
    shade(x - 90., top, 90., high, 0., 0.66);
    rect(x, top, PLACE.0, high, INK, 0.66);
    rect(x - 10., PLACE.1 - 24., 2., rows * STEP + 22., ICE, 0.8);
    text(x, PLACE.1 - 26., "YOUR KEYS", 1.5, ICE);
    for (i, (key, what)) in CARD.iter().enumerate() {
        let y = PLACE.1 + i as f32 * STEP;
        let key = set.keys.spell(key);
        if key.trim().is_empty() {
            continue; // Nothing is set for this one.
        }
        text(x, y, &key, 1.5, GOLD);
        text(x + 138., y, what, 1.5, WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_names_real_keys_and_leaves_again() {
        let set = Settings::default();
        for (key, _) in CARD {
            let shown = set.keys.spell(key);
            assert!(!shown.contains('[') && !shown.trim().is_empty(), "{key} is not in keys.rs");
            // The names stand in a column of their own.
            assert!(measure(&shown, 1.5) < 130., "{shown} is too long");
        }
        for (_, what) in CARD {
            assert!(138. + measure(what, 1.5) < PLACE.0 - 16., "{what} runs off the screen");
        }
        assert!(PLACE.1 + CARD.len() as f32 * STEP + 10. <= LIST, "it lies on the list of rounds");
        assert_eq!(presence(0.), 0.);
        assert_eq!(presence(10.), 1.);
        assert_eq!(presence(60.), 0.);
    }
}

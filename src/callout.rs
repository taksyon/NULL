//! The words beside the crosshair while a Glitch is aimed: how far it goes, and what is
//! special about the place where it ends.
//!
//! The place itself is shown by the mark on the floor and by the mist that rises from it
//! (marker.rs). Whoever looks straight ahead has both of them right under the crosshair, and
//! small, so a line of text there would cover them. That is why the words keep to the right of
//! them, and why an ordinary floor gets no word at all.
use super::*;

/// From the middle of the crosshair to the words: at least, and at most. Whoever stands so
/// close that this is not enough shows hardly anything of the mist.
const CLEAR: f32 = 30.;
const WIDEST: f32 = 120.;
/// Half the width in metres of what has to stay free, the mark or a body with its coat, and
/// how high it is.
const BODY: f32 = 0.42;
const TALL: f32 = 1.84;
/// Size of the letters.
const SIZE: f32 = 1.5;

/// The distance has the pale steel of the mark, not the colour of the crosshair: it is there
/// all the time and says nothing new.
const STEEL: u32 = 0x9db4bc;

/// The dark ice and the dark pink behind a word.
const SHADE: [u32; 2] = [0x1f7f78, 0xa81e55];

/// What is special about the end of a jump, if anything is, and how far away it is.
fn words(g: &Game, reach: &Option<Reach>) -> (&'static str, String) {
    let Some(r) = reach else { return ("TOO CLOSE", String::new()) };
    if g.energy < g.glitch_cost() {
        return ("LOW POWER", String::new());
    }
    let what = match r {
        _ if r.ledge.is_some() => "CLIMB",
        _ if marker::held(r).is_some() => "HOLD",
        _ if !r.ground => "AIR",
        _ if r.low => "CROUCH",
        _ => "",
    };
    // Whole metres. Tenths would never stand still.
    (what, format!("{:.0} M", (r.p - g.b.p).len()))
}

/// Where the words begin on the virtual screen: to the right of the crosshair, and of
/// whatever stands at the end of the jump, if that is at the same height.
fn beside(lens: &Lens, reach: &Option<Reach>) -> f32 {
    let mid = lens.width * 0.5;
    let edge = reach.as_ref().map_or(0., |r| {
        let at = |y: f32| lens.at(r.p + lens.right * BODY + Y * y);
        let ((x, bottom, ahead), (_, top, _)) = (at(0.), at(TALL));
        if ahead && bottom > 350. && top < 370. { x } else { 0. }
    });
    (edge + 14.).clamp(mid + CLEAR, mid + WIDEST)
}

/// `goal`: where the distance to the next goal is written, if that is on the screen.
pub(super) unsafe fn draw(g: &Game, lens: &Lens, reach: &Option<Reach>, goal: Option<(f32, f32)>) {
    if !g.aim {
        return;
    }
    let ((what, far), x) = (words(g, reach), beside(lens, reach));
    let gap = if what.is_empty() { 0. } else { measure(what, SIZE) + 9. };
    let mut y = 360. - 3.5 * SIZE;
    // Never one on top of the other.
    if let Some((mx, my)) = goal {
        if mx + 26. > x && mx - 26. < x + gap + measure(&far, SIZE) && my - 14. < y && my + 38. > y {
            y = my + 38.;
        }
    }
    if g.energy >= g.glitch_cost() {
        // Its colours do not quite meet, like those of the mark: ice sticks out on the left, pink
        // on the right. Half a line is enough, the word has to be read.
        text(x - 0.9, y, what, SIZE, SHADE[0]);
        text(x + 0.9, y, what, SIZE, SHADE[1]);
    }
    text(x, y, what, SIZE, aim_tint(g, reach));
    text(x + gap, y, &far, SIZE, STEEL);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aiming(p: V, yaw: f32, pitch: f32) -> (Game, Option<Reach>, Lens) {
        let mut g = Game::new();
        g.b.p = p;
        for _ in 0..30 {
            g.tick(1. / 120., &[0; 512]);
        }
        (g.yaw, g.pitch, g.aim) = (yaw.to_radians(), pitch.to_radians(), true);
        let (reach, lens) = (g.reach(), Lens::new(&g, 1280., 0.75));
        (g, reach, lens)
    }

    /// The most common aim of all goes straight ahead and as far as possible. Then the end of
    /// the jump is right below the crosshair, where the words used to be.
    #[test]
    fn the_words_never_cover_the_place_they_are_about() {
        let mut seen = 0;
        for (p, yaw) in [(V(-0.7, 0., -11.6), 0.), (V(0., 0., 19.), 13.), (V(0., 0., 12.), 340.), (V(8., 0., -4.), 270.)] {
            for pitch in -120..=6 {
                let (g, reach, lens) = aiming(p, yaw, pitch as f32 * 0.5);
                let Some(r) = reach else { continue };
                seen += 1;
                let left = beside(&lens, &reach);
                assert!(left >= 640. + CLEAR);
                // The words are 11 units high. The mark, and the body on it.
                for (wide, low, high) in [(0.38, 0., 0.02), (0.30, 0., TALL)] {
                    let (x, bottom, _) = lens.at(r.p + lens.right * wide + Y * low);
                    let (_, top, _) = lens.at(r.p + lens.right * wide + Y * high);
                    let level = top < 368. && bottom > 352.;
                    assert!(!level || x < left || left > 640. + WIDEST - 1., "{:?} {pitch}: {x} and {left}", g.b.p);
                }
            }
        }
        assert!(seen > 300, "only {seen} targets");
    }

    /// Nothing to be said about a floor. Holding on to a pipe is as safe as a floor, and only
    /// what ends in a fall is called air.
    #[test]
    fn only_a_special_end_gets_a_word() {
        let (mut g, _, _) = aiming(V(0., 0., 12.), 0., -10.);
        let floor = Reach { p: V(0., 0., 8.), ground: true, low: false, ledge: None };
        let route = &pipes::ROUTES[0];
        let pipe = Reach { p: route.hang(route.foot.1 + 1.), ground: false, ..floor };
        let of = |g: &Game, r: Option<Reach>| {
            let (what, far) = words(g, &r);
            (what, far, aim_tint(g, &r))
        };
        let far = |m: u32| format!("{m} M");
        assert_eq!(of(&g, Some(floor)), ("", far(4), ICE));
        assert!(matches!(of(&g, Some(pipe)), ("HOLD", _, ICE)));
        assert_eq!(of(&g, Some(Reach { ledge: Some((V(0., 3., 8.), Z)), ..floor })), ("CLIMB", far(4), ICE));
        assert_eq!(of(&g, Some(Reach { low: true, ..floor })), ("CROUCH", far(4), ICE));
        assert_eq!(of(&g, Some(Reach { ground: false, p: V(0., 0., 7.), ..floor })), ("AIR", far(5), GOLD));
        assert_eq!(of(&g, None), ("TOO CLOSE", String::new(), RED));
        g.energy = 0.;
        assert_eq!(of(&g, Some(floor)), ("LOW POWER", String::new(), RED));
    }
}

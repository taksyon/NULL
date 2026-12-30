//! Breaking glass: films and pictures of what shards.rs and splinters.rs make of it. Part of
//! portrait.rs.
//!
//! Every view begins with the blow, so a film shows the whole story:
//! `dev/film glass-tough 0.0333 24`. For single pictures (`dev/shot -mid`) there are views
//! that begin in the middle of it, and those with "after" in their name show what is left in
//! the end. What all of it costs in milliseconds: `NULL_COST=1`, see portrait.rs.
use super::*;
use crate::shards::Blow;

/// Look from `eye` towards `at`, without hands or a body in the way.
fn watch(s: &mut Scenery, eye: V, at: V) {
    let d = (at - eye).unit();
    s.targets.lens = Some((eye, d.0.atan2(-d.2), d.1.asin()));
    s.targets.photo = true;
}
/// The pane whose middle is closest to `p`.
fn pane(g: &Game, p: V) -> usize {
    let far = |i: &usize| (g.w[*i].p - p).len();
    (0..g.w.len()).filter(|&i| g.w[i].kind == Kind::Glass).min_by(|a, b| far(a).total_cmp(&far(b))).unwrap()
}
/// Break the pane at `p`, `off` metres from its middle, along `way`.
fn hit(s: &mut Scenery, p: V, off: V, way: V, wide: f32) {
    let i = pane(&s.g, p);
    let b = s.g.w[i];
    let blow = Blow::on(&b, b.p + off, way, wide);
    s.g.shatter(i, blow);
}
/// A shot through a pane of the tower, seen from the street.
fn tough(s: &mut Scenery) {
    watch(s, V(12.4, 1.62, -30.1), V(13.1, 1.7, -34.));
    hit(s, V(13., 2.4, -34.), V(0.25, -0.5, 0.), V(0., 0., -9.), 0.12);
}
/// The blade through a shop window.
fn plain(s: &mut Scenery) {
    watch(s, V(10.6, 1.62, 5.9), V(10.1, 1.3, 2.9));
    hit(s, V(10.2, 1.6, 2.88), V(0.2, 0.1, 0.), V(-1.8, -1.2, -4.2), 0.3);
}
/// A bolt through a window of the pump works, with the lamp of the room behind it.
fn wired(s: &mut Scenery) {
    watch(s, V(-10.9, 5.75, -2.3), V(-11.4, 5.5, -4.15));
    hit(s, V(-11.4, 5.62, -4.15), V(0.2, 0.15, 0.), V(0., 0., -9.), 0.12);
}
/// The same from the walkway outside, in the light of a lamp on the wall.
fn wired_side(s: &mut Scenery) {
    watch(s, V(-6.5, 5.9, 4.2), V(-8.35, 5.6, 4.75));
    hit(s, V(-8.35, 5.8, 4.55), V(0., 0.2, 0.1), V(-9., 0., 0.), 0.12);
}
/// Somebody falls through a skylight.
fn skylight(s: &mut Scenery) {
    watch(s, V(-12.6, 5.6, 7.7), V(-14.6, 6.9, 6.));
    hit(s, V(-14.65, 7.89, 5.95), V(0.1, 0., 0.05), V(0., -6., 0.), 0.5);
}
/// An explosion in front of the glass front of an office floor, seen from across the court.
fn row(s: &mut Scenery) {
    watch(s, V(-3.6, 11.9, -50.4), V(0.6, 11., -46.));
    s.g.shatter_near(V(0., 11.6, -44.4), 5.6, 13.);
}
/// What the player sees of it: the blade goes through a pane of the lobby.
fn slit(s: &mut Scenery) {
    (s.g.b.p, s.g.yaw, s.g.pitch) = (V(13., 0.3, -32.6), 0., 0.02);
    s.hold(&[], 0.5);
    s.g.attack(true);
}
/// Somebody outside shoots, and the player stands behind the pane.
fn face(s: &mut Scenery) {
    (s.g.b.p, s.g.yaw, s.g.pitch) = (V(13., 0.3, -35.6), 3.1416, 0.05);
    s.hold(&[], 0.5);
    hit(s, V(13., 2.4, -34.), V(-0.2, -0.3, 0.), V(0.6, -0.3, -9.), 0.12);
}
/// Somebody has been thrown through a pane of the lobby.
fn flesh(s: &mut Scenery) {
    watch(s, V(12.1, 1.62, -31.6), V(13., 1.7, -34.));
    let b = s.g.w[pane(&s.g, V(13., 2.4, -34.))];
    let blow = Blow::on(&b, b.p + V(0.2, -0.3, 0.), V(0.5, -1., -7.), 0.55);
    let i = pane(&s.g, b.p);
    s.g.shatter(i, Blow { flesh: true, ..blow });
}
/// The moment before: the key is pressed, and the blade is on its way. For the eye the pane
/// has to look as it did a moment ago.
fn swing(s: &mut Scenery) {
    (s.g.b.p, s.g.yaw, s.g.pitch) = (V(13., 0.3, -35.6), 3.1416, 0.05);
    s.hold(&[], 0.5);
    let i = pane(&s.g, V(13., 2.4, -34.));
    let b = s.g.w[i];
    s.g.shatter(i, Blow { late: 0.09, ..Blow::on(&b, b.p, V(0., 0., 4.), 0.3) });
}
/// The same story, but the picture begins some time after the blow.
fn later(s: &mut Scenery, play: fn(&mut Scenery), t: f32) {
    play(s);
    s.hold(&[], t);
}
fn floor(s: &mut Scenery) {
    watch(s, V(3.6, 26.6, -48.4), V(1., 24.6, -52.));
    hit(s, V(1., 24.94, -51.), V(0.2, 0., 0.1), V(0., -6., 0.), 0.4);
}

/// How long the pictures take while it happens: a hundred in a row, as in play, each of them
/// once without the glass and once with it. `picture` draws one of the two and says how many
/// milliseconds that took. Other programs use the graphics card as well, so it takes nine
/// tries, and for each moment the one in the middle counts.
pub(super) fn story(g: &Game, mut picture: impl FnMut(&Game, usize) -> f32) {
    let mut more = vec![Vec::new(); 100];
    for _ in 0..9 {
        let mut g = g.clone();
        // Nobody has thought about these panes yet.
        g.heap = Default::default();
        for list in &mut more {
            g.tick(1. / 120., &[0; 512]);
            g.sounds.clear();
            let mut without = g.clone();
            without.breaks.clear();
            let less = picture(&without, 0);
            list.push(picture(&g, 1) - less);
        }
    }
    let middle: Vec<f32> = more.iter_mut().map(|list| {
        list.sort_by(f32::total_cmp);
        list[list.len() / 2]
    }).collect();
    let mean = |part: &[f32]| part.iter().sum::<f32>() / part.len() as f32;
    let (worst, at) = middle.windows(8).enumerate().map(|(i, w)| (mean(w), i + 4)).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
    println!("    while it breaks: {:+.2} ms on average, {worst:+.2} ms around {:.2} s, the first pictures {:+.2} {:+.2} {:+.2} ms", mean(&middle), at as f32 / 120., middle[0], middle[1], middle[2]);
}

pub(super) fn shots() -> Vec<Shot> {
    let shot = |name, play| Shot { name, camera: None, fov: 74., play };
    vec![
        shot("glass-tough", tough),
        shot("glass-tough-late", |s| {
            tough(s);
            s.hold(&[], 0.5)
        }),
        // The same from inside, where the crumbs fly to, and along the front.
        shot("glass-tough-in", |s| {
            tough(s);
            watch(s, V(12.2, 1.62, -38.2), V(13., 1.6, -34.))
        }),
        shot("glass-tough-side", |s| {
            tough(s);
            watch(s, V(9.6, 1.62, -32.4), V(13., 1.1, -34.2))
        }),
        shot("glass-tough-calm", tough),
        shot("glass-plain", plain),
        shot("glass-plain-side", |s| {
            plain(s);
            watch(s, V(12.6, 1.5, 4.7), V(10.2, 0.7, 2.6))
        }),
        shot("glass-wired", wired),
        shot("glass-wired-side", wired_side),
        shot("glass-skylight", skylight),
        shot("glass-slit", slit),
        shot("glass-face", face),
        shot("glass-swing", swing),
        shot("glass-row", row),
        shot("glass-floor", floor),
        shot("glass-flesh", flesh),
        // In the middle of it.
        shot("glass-tough-crack-mid", |s| later(s, tough, 0.05)),
        shot("glass-tough-mid", |s| later(s, tough, 0.42)),
        shot("glass-tough-calm-mid", |s| later(s, tough, 0.42)),
        shot("glass-plain-mid", |s| later(s, plain, 0.40)),
        shot("glass-wired-mid", |s| later(s, wired, 0.30)),
        shot("glass-skylight-mid", |s| later(s, skylight, 0.40)),
        shot("glass-floor-mid", |s| later(s, floor, 0.40)),
        shot("glass-row-mid", |s| later(s, row, 0.30)),
        shot("glass-slit-mid", |s| later(s, slit, 0.45)),
        shot("glass-face-mid", |s| later(s, face, 0.20)),
        shot("glass-flesh-mid", |s| later(s, flesh, 0.30)),
        shot("glass-flesh-bloodless-mid", |s| later(s, flesh, 0.30)),
        // What is left.
        shot("glass-tough-after", |s| {
            tough(s);
            s.hold(&[], 6.);
            watch(s, V(12., 1.62, -32.2), V(13.2, 0.2, -34.6))
        }),
        shot("glass-tough-floor", |s| {
            tough(s);
            s.hold(&[], 6.);
            watch(s, V(12.6, 0.75, -33.3), V(13.1, 0.3, -34.8))
        }),
        shot("glass-plain-after", |s| {
            plain(s);
            s.hold(&[], 6.);
            watch(s, V(10.7, 1.62, 4.9), V(10.2, 0.5, 2.7))
        }),
        shot("glass-wired-after", |s| {
            wired(s);
            s.hold(&[], 7.)
        }),
        shot("glass-skylight-after", |s| {
            skylight(s);
            s.hold(&[], 7.);
            watch(s, V(-12.4, 5.9, 7.9), V(-14.8, 5.6, 5.9))
        }),
        shot("glass-row-after", |s| {
            row(s);
            s.hold(&[], 7.)
        }),
    ]
}

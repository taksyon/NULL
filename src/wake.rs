//! Draws what a slide leaves hanging in the air: thin streaks of fine water along both sides on the wet street, pale streaks of dust on dry stone.
//!
//! Single drops are thinner than a pixel from a few metres away, and a dark street swallows
//! them. What reads at a glance is the fine water between them, which catches every lamp
//! and sign nearby. So the fan of a slide is drops (splatter.rs) in a sheet of mist, and the
//! mist is drawn here with the steam (plumes.rs): not as round puffs, which look like smoke,
//! but as thin streaks lying along their flight, never higher than a shin. They take the light of the
//! place and add none, so LOW quality and LIGHTNING / SOFT show the same thing.
//!
//! Where each wisp is and how old comes from skid.rs.
use super::*;
use plumes::{Puff, Streak};

/// The dust of a slide indoors. Half the length of a streak in metres when new, and what it
/// gains while it hangs; half its thickness likewise; how much of the floor behind it hides
/// at most; and how fast it appears (1 / this of its time).
const DUST_LONG: (f32, f32) = (0.30, 0.45);
const DUST_FLAT: (f32, f32) = (0.022, 0.035);
const DUST_COVER: f32 = 0.42;
const DUST_IN: f32 = 30.;

pub(super) fn mist(g: &Game, camera: &hall::Camera, _puffs: &mut Vec<Puff>, streaks: &mut Vec<Streak>) {
    let Some(first) = g.wake.first() else { return };
    let light = lamps::at(g, first.0);
    for (p, v, age, tag) in &g.wake {
        if camera.away(*p) > 40. || !camera.sees(*p, 0.8) {
            continue;
        }
        let (much, dust, luck) = skid::wisp(*tag);
        let a = (age / if dust { skid::DUST_LASTS } else { skid::MIST_LASTS }).min(1.);
        let l = lamps::scatter(g, &light, *p);
        if dust {
            // It is there within two pictures, because the slide leaves it behind at once,
            // and thins out slowly: nothing pops.
            let shown = (a * DUST_IN).min(1.) * (1. - a) * (1. - a);
            let away = camera.away(*p);
            let near = ((away - 0.25) / 0.9).clamp(0.25, 1.);
            // Pale as the stone it came from, in the light of the place and with none of
            // its own: the same on LOW quality and with LIGHTNING / SOFT.
            let grey = (l.0 + l.1 + l.2) / 3. + 0.012;
            let pale = (l * 0.25 + V(0.80, 0.76, 0.70) * grey) * 1.3;
            // A round puff was a faint smudge. Dust from under a sliding body is dragged
            // along the floor and stays below the ankle: a long flat streak, like the water
            // outside, but slower and longer there. It lies level, whatever its way up was.
            let long = (DUST_LONG.0 + DUST_LONG.1 * a.sqrt()) * (0.7 + 0.6 * luck);
            let way = V(v.0, 0., v.2);
            let along = if way.len() > 0.005 { way.unit() } else { V(1., 0., 0.) } * long;
            let wide = (DUST_FLAT.0 + DUST_FLAT.1 * a.sqrt()).min(0.012 + away * 0.02);
            streaks.push(Streak { p: *p, along, wide, cover: DUST_COVER * much.sqrt() * shown * near, seed: luck, light: pale });
        } else {
            // Water is there at once and gone at once: a quarter of its time to show, and
            // then it thins out evenly.
            let shown = (a * 5.).min(1.) * (1. - a);
            // Nothing of it may lie between the lens and the picture, where a thread seen
            // from its end is a soft grey blot: within 0.8 m of the eyes it is not drawn at
            // all, and up to twice that it is only on its way in. Close by it is also thin,
            // a thread and no puff: its full width is for whoever looks on from five
            // metres or more.
            let away = camera.away(*p);
            let near = ((away - 0.8) / 0.8).clamp(0., 1.);
            if near <= 0. {
                continue;
            }
            // Fine water scatters every colour alike, so it is whiter than the ground it
            // came from, and the night sky gives it a cool edge.
            let grey = (l.0 + l.1 + l.2) / 3.;
            let white = (l * 0.3 + V(grey, grey, grey) * 0.7) * 1.25 + V(0.030, 0.042, 0.060);
            // A thread along its flight, which grows longer as it is pulled apart.
            let long = (0.13 + 0.26 * a) * (0.7 + 0.6 * luck);
            let along = if v.len() > 0.05 { v.unit() } else { V(1., 0., 0.) } * long;
            streaks.push(Streak { p: *p, along, wide: (0.018 + 0.03 * a).min(away * 0.006), cover: 0.40 * much.sqrt() * shown * near, seed: luck, light: white });
        }
    }
}

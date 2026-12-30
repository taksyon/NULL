//! The middle of the approach: what joins the works in the west and Market Row in the
//! east. x -6.5 to 6.5, z -21 to -5.
//!
//! The street ends at the foot of the tower's terrace. A guarded gate used to stand here.
//! Now the underpass below the terrace is open day and night, because nobody who has any
//! business in the tower comes in this way:
//!
//! ```text
//!       forecourt
//!   +-------+     +---------+   z -21
//!   |       | un- |         |
//!   |terrace| der-| terrace |   everything above 3.3 m is solid up to the terrace
//!   |       | pass|         |   on top at 20 m
//!   +-------+     +---------+   z -11
//!  ====== footbridge at 4 m =====   from gallery to gallery
//!     [switch house]                its roof is a hiding place below the bridge
//!       street
//! ```
//! This file says what is solid, where the lamps are and who is here. midfront.rs draws
//! the details.
use super::*;

/// Outline of the terrace block, and of the underpass through it.
pub const TERRACE: Rect = [-5.5, 5.5, -21., -11.];
pub const UNDER: Rect = [-2.6, 1.2, -21., -11.];
/// Height of its ceiling.
pub const HEAD: f32 = 3.3;
/// The room of the gatekeeper beside it, and how high it is. A window looks out on the street.
pub const BOOTH: Rect = [2.1, 4.5, -12.9, -11.25];
pub const BOOTH_TOP: f32 = 2.95;
/// Middle, width, sill and height of that window.
pub const LOOKOUT: (f32, f32, f32, f32) = (3.225, 1.75, 1.08, 1.18);
/// The switch house, 3 m high.
pub const SWITCH: Rect = [-5., -2.2, -7., -5.];
pub const SWITCH_TOP: f32 = 3.;
/// Side rails of the footbridge, and where one of them is missing.
pub const BRIDGE: (f32, f32) = (-8.5, -6.8);
pub const BRIDGE_X: (f32, f32) = (-6.5, 6.5);
pub const DROP: (f32, f32) = (2.6, 4.2);
/// The two frames it stands on, left and right of the way to the underpass.
pub const FRAMES: [f32; 2] = [-2.35, 1.75];

/// What can be heard here, and how loud (listen.rs): the tubes in the underpass, water that
/// drips from its ceiling, the switches in their house, and the last screen of the gatekeeper.
pub fn hums() -> [(V, audio::Hum, f32); 5] {
    use audio::Hum::*;
    [
        (V(-0.7, 2.95, -12.4), Neon, 0.4),
        (V(-0.7, 2.95, -19.3), Neon, 0.3),
        (V(0.8, 0.1, -16.4), Water, 0.2),
        (V(-3.6, 1.4, -6.), Transformer, 0.5),
        (V(3.0, 1.5, -12.6), Neon, 0.22),
    ]
}
/// Is this point below, in or right in front of the terrace, or on the footbridge?
pub fn inside(p: V) -> bool {
    p.0.abs() < 6.45 && p.2 > -21.3 && p.2 < -4.8 && p.1 > -0.3 && p.1 < 5.2 && (p.1 < 3.45 || p.2 > -10.5)
}

pub fn build(l: &mut Level) {
    use Kind::*;
    let [w, e, n, s] = TERRACE;
    let [a, z, ..] = UNDER;
    // The first zone that holds a point counts, so this one comes before the street.
    l.zones.insert(0, Zone { name: "UNDERPASS", min: V(a, -0.3, n), max: V(z, HEAD, s), echo: 0.8, open: 0.25 });
    // Left and right of the underpass. What rests on them is still a `Stack` (level.rs).
    l.solid(Brick, V(w, 0., n), V(a, HEAD, s));
    // The gatekeeper has left, and the light is still on. One can get in through his window, and
    // out again the same way.
    let [bw, be, bn, _] = BOOTH;
    l.solid(Brick, V(z, 0., n), V(e, HEAD, bn));
    l.solid(Brick, V(z, 0., bn), V(bw, HEAD, s));
    l.solid(Brick, V(be, 0., bn), V(e, HEAD, s));
    l.solid(Brick, V(bw, BOOTH_TOP, bn), V(be, HEAD, s));
    let (at, w, sill, h) = LOOKOUT;
    l.wall(Brick, X, s - 0.125, (bw, be), (0., BOOTH_TOP), 0.25, Circuit::Street, &[window(at, w, sill, h)]);
    l.slab(Tile, BOOTH, 0.012, 0.012, &[]);
    // His desk stands below the window.
    l.solid(Fitting, V(bw, 0., s - 0.80), V(be, 0.86, s - 0.25));
    l.zones.insert(0, Zone { name: "GATE OFFICE", min: V(bw, -0.3, bn), max: V(be, BOOTH_TOP, s - 0.25), echo: 0.15, open: 0.05 });
    l.lamps.push(Lamp {
        p: V(2.75, 1.72, -11.9),
        color: 0xffc27a,
        reach: 5.,
        power: 1.3,
        circuit: Circuit::Street,
        min: V(bw, -0.1, bn),
        max: V(be, BOOTH_TOP, s + 2.5),
        form: Form::Glow,
        flicker: 0.,
    });
    l.solid(Steel, V(SWITCH[0], 0., SWITCH[2]), V(SWITCH[1], SWITCH_TOP, SWITCH[3]));

    // --- The footbridge ---
    let y = 4.;
    let (x0, x1) = BRIDGE_X;
    let (north, south) = BRIDGE;
    l.solid(Grid, V(x0, y - 0.12, north), V(x1, y, south));
    let mut rail = |a: f32, b: f32, z: f32| {
        l.solid(Rail, V(a, y, z - 0.03), V(b, y + 1.1, z + 0.03));
    };
    rail(x0, x1, north + 0.04);
    rail(x0, DROP.0, south - 0.04);
    rail(DROP.1, x1, south - 0.04);
    for x in FRAMES {
        for z in [north + 0.1, south - 0.1] {
            l.put(Steel, x, 0., z, V(0.16, y - 0.12, 0.16));
        }
    }

    // --- Lamps ---
    // Cold tubes in the underpass: the one cold light in the street says where the tower
    // is. The third one gave up years ago.
    for (at, reach, power, flicker) in [(-12.4, 13., 1.5, 0.), (-19.3, 8.5, 0.85, 1.3)] {
        l.lamps.push(Lamp {
            p: V(-0.7, 2.95, at),
            color: 0xbfe2ec,
            reach,
            power,
            circuit: Circuit::Street,
            min: V(a - 3., -0.3, n - 4.),
            // Out onto the wet street, towards whoever comes from there.
            max: V(z + 3., HEAD, s + 9.),
            form: Form::Tube,
            flicker,
        });
    }
    l.street_lamps(&[
        // Beside the door of the switch house, and at the window of the gatekeeper.
        (-3.6, 2.7, -4.7, 0xffa04a, 6., 0.4, 0.),
        (3.4, 2.75, -10.6, 0xffb060, 6.5, 0.45, 0.),
        // On the bridge, above whoever leans over it.
        (-1.9, 6.35, -8.35, 0xffb060, 6.5, 0.5, 0.),
    ]);
}

/// What people have left in and beside the underpass. It is dry and lit all night, so somebody
/// sleeps here. See clutter.rs for how the lists work.
pub fn furnish(l: &mut Level) {
    use crate::clutter::{put, Piece::*};
    const S: f32 = 0.;
    const E: f32 = 90.;
    const W: f32 = -90.;
    // The room of the gatekeeper.
    put(l, 0., &[
        (Chair, 3.12, -12.34, 24.), (Lamp, 2.55, -11.58, 150.), (Thermos, 2.86, -11.46, 40.), (Papers, 3.3, -11.56, 8.),
        (Clipboard, 3.72, -11.52, -20.), (Clock, 3.62, -12.9, S), (Boots, 4.25, -12.68, 10.),
    ]);
    // The underpass: notices in layers, and below them a bed of blankets.
    put(l, 0., &[
        (Notices, -2.55, -12.75, E), (Oldnotices, -2.55, -14.05, E), (Missing, -2.55, -15.1, E), (Curfew, -2.55, -17.1, E),
        (Blanket, -2.02, -15.75, 3.), (Suitcase, -2.4, -14.55, 86.), (Bag, -2.2, -17.0, 40.), (Boots, -1.86, -14.62, 70.),
        (Oldnotices, 1.15, -13.0, W), (Recall, 1.15, -14.1, W), (LostCat, 1.15, -14.85, W), (Cardboard, 1.1, -15.95, W),
    ]);
}

/// Who is here.
pub fn people(l: &mut Level) {
    use Act::*;
    // Somebody with an umbrella in front of the light, on the way to the forecourt and
    // back: the first person anybody sees in this game.
    l.cast.push(Spawn { role: Role::Civilian, look: Look::Civilian(133), route: vec![
        post(-0.9, 0., -8.4, 0.1, -1., 30., Idle),
        post(0.1, 0., -23.4, 0., -1., 40., Idle),
        post(-0.4, 0., -3.6, 0.2, 1., 12., Idle),
    ]});
    let mut one = |look: u8, p: V, face: V, act: Act| {
        l.cast.push(Spawn { role: Role::Civilian, look: Look::Civilian(look), route: vec![post(p.0, p.1, p.2, face.0, face.2, 90., act)] });
    };
    // Somebody under the awning of the canteen, between two shifts.
    one(134, V(-5.74, 0., 13.3), V(1., 0., -0.25), Idle);
    // Somebody on the bridge who watches the street.
    one(131, V(-0.9, 4., -7.35), V(0.15, 0., 1.), Idle);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quiet() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.cams.clear();
        g
    }
    /// Run from point to point without ever letting go of the key.
    fn sprint(g: &mut Game, points: &[V]) -> Result<f32, String> {
        g.b = body(points[0] + Y * 0.02);
        g.b.ground = true;
        let mut keys = [0; 512];
        (keys[26], keys[225]) = (1, 1);
        let mut time = 0;
        for (k, goal) in points.iter().enumerate().skip(1) {
            let limit = time + 120 * 2 + ((*goal - points[k - 1]).flat().len() * 24.) as i32;
            while (*goal - g.b.p).flat().len() > 0.45 || (goal.1 - g.b.p.1).abs() > 1. {
                let to = *goal - g.b.p;
                g.yaw = to.0.atan2(-to.2);
                g.tick(1. / 120., &keys);
                time += 1;
                if time > limit {
                    return Err(format!("stuck at {:?} on the way to {goal:?}", g.b.p));
                }
            }
        }
        if g.hp < 100. { Err(format!("{} hp left", g.hp)) } else { Ok(time as f32 / 120.) }
    }

    /// From the first step of the game to the forecourt, up and across the bridge, and once
    /// around everything.
    #[test]
    fn the_two_halves_are_one_place() {
        for way in [
            &[START, V(-0.7, 0., 3.), V(-0.7, 0., -23.)][..],
            // Up in the west, across, and down in the east.
            &[START, V(-9.8, 0., 17.8), V(-18.6, 4., 17.8), V(-18.6, 4., 15.), V(-9., 4., 13.4), V(-7.2, 4., 10.), V(-7.2, 4., -7.65), V(7.4, 4., -7.65), V(7.4, 4., -17.7), V(15.4, 0., -17.7)],
            // Up in the east, across, and down in the west.
            &[START, V(5.6, 0., 17.7), V(12.9, 4., 17.7), V(12.9, 4., 16.), V(9.1, 4., 13.), V(9., 4., 9.), V(7.4, 4., 7.), V(7.4, 4., -7.65), V(-7.2, 4., -7.65), V(-7.2, 4., -17.8), V(-16., 0., -17.8)],
            // Through the canteen, up the alley, the forecourt, the market, and back through the kitchen.
            &[START, V(-5., 0., 12.3), V(-15.4, 0., 12.5), V(-23., 0., 12.8), V(-23.4, 0., -22.), V(23., 0., -22.), V(21.6, 0., -11.), V(21.6, 0., 15.), V(12., 0., 15.), V(9., 0., 13.), V(4.6, 0., 13.)],
        ] {
            for back in [false, true] {
                let mut points = way.to_vec();
                if back {
                    points.reverse();
                }
                let end = sprint(&mut quiet(), &points);
                assert!(end.is_ok(), "{:?} back {back}: {end:?}", way[1]);
            }
        }
    }

    /// Whoever is on the bridge can jump off where the railing is missing, and somebody can
    /// lie on the switch house below it.
    #[test]
    fn the_bridge_has_a_way_down_and_a_place_to_hide() {
        let mut g = quiet();
        let end = sprint(&mut g, &[V(3.4, 4., -7.8), V(3.4, 0., -4.)]);
        assert!(end.is_ok() || g.b.p.1 < 0.1, "{end:?}");
        let me = bounds(V(-3.6, SWITCH_TOP + 0.005, -6.4), LOW);
        assert!(!level().w.iter().any(|b| b.overlaps(me)));
        assert!(level().nav.path(START, V(0., 4., -7.6)).is_some());
        assert!(level().nav.path(START, V(-0.7, 0., -16.)).is_some());
    }

    /// Running away through rooms, lanes and over stairs is no trick: whoever has seen
    /// somebody go in comes after them and does not hang on a table on the way.
    #[test]
    fn a_guard_gives_chase_through_every_kind_of_room() {
        for (name, way) in [
            ("canteen", &[V(0., 0., 12.), V(-5., 0., 12.3), V(-15.4, 0., 12.5), V(-23., 0., 12.8)][..]),
            ("pump hall", &[V(0., 0., 1.6), V(-5., 0., 5.4), V(-22., 0., 5.6)]),
            ("kitchen", &[V(1., 0., 13.), V(9., 0., 13.), V(12., 0., 15.), V(21.6, 0., 15.)]),
            ("arcade", &[V(1., 0., 1.6), V(4.6, 0., 4.6), V(21.6, 0., 4.6)]),
            ("underpass", &[V(-0.7, 0., 2.), V(-0.7, 0., -24.)]),
            ("bridge", &[V(0., 0., 19.), V(5.6, 0., 17.7), V(12.9, 4., 17.7), V(12.9, 4., 16.), V(9.1, 4., 13.), V(9., 4., 9.), V(7.4, 4., 7.), V(7.4, 4., -7.65), V(-7.2, 4., -7.65)]),
        ] {
            let mut g = Game::new();
            g.menu = false;
            let i = g.guards.iter().position(|v| v.role == Role::Guard).unwrap();
            g.guards.swap(1, i);
            g.guards.truncate(2);
            g.guards[1].b = body(way[0] + V(0.8, 0.02, 0.8));
            g.b = body(way[0] + Y * 0.02);
            g.b.ground = true;
            let end = way[way.len() - 1];
            let mut keys = [0; 512];
            (keys[26], keys[225]) = (1, 1);
            let (mut next, mut nearest, mut seen) = (1, 99f32, 0);
            for step in 0..120 * 75 {
                if let Some(goal) = way.get(next) {
                    let to = *goal - g.b.p;
                    g.yaw = to.0.atan2(-to.2);
                    next += (to.flat().len() < 0.45) as usize;
                } else {
                    keys = [0; 512];
                    nearest = nearest.min((g.guards[1].b.p - end).len());
                }
                if step % 60 == 0 {
                    let eye = g.guards[1].b.p + Y * 1.5;
                    seen += (next == way.len() && clear(&g.w, eye, g.b.p + Y * 1.2)) as i32;
                    // Nobody loses sight of them, and nobody dies of it.
                    g.guards[1].known = g.b.p;
                    g.think(1, Mind::Combat);
                }
                g.hp = 100.;
                g.tick(1. / 120., &keys);
            }
            assert_eq!(next, way.len(), "{name}: the player hangs at {:?}", g.b.p);
            // Close enough to shoot is close enough, as long as nothing is between them.
            assert!(nearest < 20. && seen > 5, "{name}: the guard is left behind at {:?}", g.guards[1].b.p);
        }
    }

    /// Run with `cargo test --release -- --ignored --nocapture wander`: somebody who runs,
    /// jumps and uses Glitch at random all over the place. Prints where that ends badly.
    #[test]
    #[ignore = "a search, takes a while"]
    fn wander() {
        let l = level();
        let spots: Vec<V> = l.nav.nodes.iter().copied().filter(|n| n.0.abs() < 24. && n.2 > -24. && n.2 < 23. && n.1 > -0.5).collect();
        println!("{} places", spots.len());
        let mut dice = 12345u32;
        let mut roll = |n: usize| {
            dice = dice.wrapping_mul(1664525).wrapping_add(1013904223);
            (dice >> 8) as usize % n
        };
        for round in 0..1500 {
            let mut g = quiet();
            g.b = body(spots[roll(spots.len())] + Y * 0.02);
            g.b.ground = true;
            let mut keys = [0u8; 512];
            keys[26] = 1;
            keys[225] = 1;
            let mut moved = g.b.p;
            let mut still = 0;
            for step in 0..120 * 60 {
                if step % 40 == 0 {
                    g.yaw += (roll(200) as f32 - 100.) * 0.02;
                    g.pitch = (roll(100) as f32 - 40.) * 0.01;
                    keys[44] = (roll(4) == 0) as u8;
                    if roll(7) == 0 {
                        g.energy = 100.;
                        g.power(0);
                    }
                    g.hp = 100.;
                }
                g.tick(1. / 120., &keys);
                let p = g.b.p;
                // Over the edge of the platform is allowed. Next round.
                if p.0.abs() > 29.5 || !(-33.5..23.5).contains(&p.2) {
                    break;
                }
                if p.1 < -9. || !p.0.is_finite() {
                    println!("round {round}: fell out of the world near {moved:?}, now {p:?}");
                    break;
                }
                if step % 120 == 0 {
                    still = if (p - moved).len() < 0.25 { still + 1 } else { 0 };
                    moved = p;
                    if still == 6 {
                        // Is there really no way out without jumping?
                        let out = (0..8).filter(|k| {
                            g.b = body(p);
                            g.b.ground = true;
                            g.yaw = *k as f32 * std::f32::consts::FRAC_PI_4;
                            keys[44] = 0;
                            (0..240).for_each(|_| g.tick(1. / 120., &keys));
                            (g.b.p - p).len() > 1.5
                        });
                        println!("round {round}: hardly moves at {p:?}, {} of 8 ways out", out.count());
                        break;
                    }
                }
            }
        }
    }

    /// Through the broken window into the room of the gatekeeper, and out again the same way.
    #[test]
    fn whoever_climbs_into_the_gate_office_gets_out_again() {
        let mut g = quiet();
        g.shatter_near(V(LOOKOUT.0, 1.6, TERRACE[3] - 0.1), 1.2, 1.);
        g.b = body(V(LOOKOUT.0, 0.02, -10.2));
        let mut keys = [0; 512];
        let mut go = |g: &mut Game, yaw: f32, goal: f32| {
            g.yaw = yaw;
            for t in 0..120 * 8 {
                // Forward and crouched, with a jump every second.
                (keys[26], keys[224], keys[44]) = (1, 1, (t % 120 > 60 && t % 120 < 90) as u8);
                g.tick(1. / 120., &keys);
                if (g.b.p.2 - goal).abs() < 0.3 && g.b.ground {
                    return true;
                }
            }
            false
        };
        assert!(go(&mut g, 0., -12.3), "stays outside at {:?}", g.b.p);
        assert!(go(&mut g, std::f32::consts::PI, -9.6), "locked in at {:?}", g.b.p);
        assert_eq!(g.hp, 100.);
    }
    /// No room is dead silent: something hums, drips or simmers in each of them.
    #[test]
    fn every_room_of_the_quarter_has_a_sound() {
        let hums: Vec<V> = westside::hums().into_iter().chain(eastside::hums()).chain(hums()).map(|h| h.0).collect();
        let mut rooms = 0;
        for z in level().zones.iter().filter(|z| z.min.0 > -21. && z.max.0 < 21. && z.min.2 > -21.5 && z.max.2 < 18. && z.min.1 > -1. && z.max.1 < 8.1 && z.open < 0.5) {
            // The fan of the neighbours is right outside the window of the empty room.
            let near = |p: V| (0..3).all(|i| {
                let (p, a, b) = ([p.0, p.1, p.2][i], [z.min.0, z.min.1, z.min.2][i], [z.max.0, z.max.1, z.max.2][i]);
                p > a - 0.8 && p < b + 0.8
            });
            rooms += 1;
            assert!(hums.iter().any(|p| near(*p)), "nothing to hear in {} {:?} {:?}", z.name, z.min, z.max);
        }
        assert!(rooms >= 12, "{rooms}");
    }

    /// Whoever flees into a house does not measure the distance to the frame of its door. A
    /// hand's width too far to the side must not end the escape, and a real wall still does.
    #[test]
    fn a_shoulder_against_a_door_frame_does_not_stop_a_run() {
        let mut keys = [0u8; 512];
        (keys[26], keys[225]) = (1, 1);
        // The canteen from the street, the noodle kitchen from the street and from the market.
        for (at, yaw, good, bad) in [
            (V(-4., 0.02, 0.), -90f32, [12.6, 13.05], 13.9),
            (V(4.6, 0.02, 0.), 90., [12.42, 13.58], 14.1),
            (V(21.4, 0.02, 0.), -90., [14.42, 15.58], 13.9),
        ] {
            let inside = |z: f32| {
                let mut g = quiet();
                g.boxes.clear();
                g.b = body(V(at.0, at.1, z));
                g.yaw = yaw.to_radians();
                for _ in 0..72 {
                    g.tick(1. / 120., &keys);
                }
                (g.b.p.0 - at.0).abs() > 3.2
            };
            for z in good {
                assert!(inside(z), "stopped by the frame at {} {z}", at.0);
            }
            assert!(!inside(bad), "through the wall at {} {bad}", at.0);
        }
    }

    /// Does the mark of a Glitch tell the truth? From everywhere in the quarter to balconies,
    /// awnings and roofs: whoever is promised a floor has to stand there half a second later.
    /// `cargo test --release -- --ignored --nocapture promises`
    #[test]
    #[ignore = "a search, takes a while"]
    fn promises() {
        let l = level();
        let spots: Vec<V> = l.nav.nodes.iter().copied()
            .filter(|n| n.0.abs() < 24. && n.2 > -24. && n.2 < 23. && n.1 > -0.5 && n.1 < 19.).collect();
        let mut dice = 4711u32;
        let mut roll = |n: usize| {
            dice = dice.wrapping_mul(1664525).wrapping_add(1013904223);
            (dice >> 8) as usize % n
        };
        let mut g = quiet();
        g.guards[0].b.p = V(0., 90., 90.);
        let (mut asked, mut bad) = (0, 0);
        for _ in 0..12000 {
            let from = spots[roll(spots.len())];
            g.b = body(from + Y * 0.02);
            (g.mantle, g.crouch, g.sneak, g.energy, g.hp) = (None, false, false, 100., 100.);
            for _ in 0..30 {
                g.tick(1. / 120., &[0; 512]);
            }
            g.yaw = roll(3600) as f32 * std::f32::consts::TAU / 3600.;
            g.pitch = roll(100) as f32 * 0.014 - 0.3;
            let (start, Some(r)) = (g.b.p, g.reach()) else { continue };
            if !r.ground && r.ledge.is_none() {
                continue;
            }
            let promised = r.ledge.map_or(r.p, |_| r.p);
            asked += 1;
            g.glitch();
            let mut heights = vec![g.b.p];
            for _ in 0..6 {
                for _ in 0..12 {
                    g.tick(1. / 120., &[0; 512]);
                }
                heights.push(g.b.p);
            }
            let end = g.b.p;
            if (end - promised).len() > 0.6 || !g.b.ground {
                bad += 1;
                if bad < 25 {
                    println!("from {start:.1?} yaw {:.0} pitch {:.0}: promised {promised:.1?} (ledge {:?}), now {end:.1?} ground {}, over {heights:.1?}", g.yaw.to_degrees(), g.pitch.to_degrees(), r.ledge.is_some(), g.b.ground);
                }
            }
            if g.guards.is_empty() || g.hp <= 0. {
                g = quiet();
            }
        }
        println!("{bad} of {asked} promises broken");
    }

    /// The same search for guards: sent from anywhere to anywhere, they have to arrive.
    /// `cargo test --release -- --ignored --nocapture errands`
    #[test]
    #[ignore = "a search, takes a while"]
    fn errands() {
        let l = level();
        let spots: Vec<V> = l.nav.nodes.iter().copied()
            .filter(|n| n.0.abs() < 24. && n.2 > -24. && n.2 < 23. && n.1 > -0.5 && n.1 < 19. && l.nav.connected(START, *n)).collect();
        let mut dice = 777u32;
        let mut roll = |n: usize| {
            dice = dice.wrapping_mul(1664525).wrapping_add(1013904223);
            (dice >> 8) as usize % n
        };
        let mut bad = 0;
        for round in 0..700 {
            let mut g = Game::new();
            g.menu = false;
            let i = g.guards.iter().position(|v| v.role == Role::Guard).unwrap();
            g.guards.swap(1, i);
            g.guards.truncate(2);
            let (from, to) = (spots[roll(spots.len())], spots[roll(spots.len())]);
            g.guards[1].b = body(from + Y * 0.02);
            let long = l.nav.path(from, to).map_or(0., |way| {
                way.iter().fold((from, 0.), |(p, sum), q| (*q, sum + (*q - p).len())).1
            });
            let limit = (long / 1.2 + 25.) as i32 * 60;
            let (mut nearest, mut arrived) = (99f32, false);
            for step in 0..limit {
                g.b.p = V(0., 90., 90.);
                g.b.v = O;
                if step % 60 == 0 {
                    g.guards[1].known = to;
                    g.think(1, Mind::Investigate);
                }
                g.tick(1. / 60., &[0; 512]);
                nearest = nearest.min((g.guards[1].b.p - to).len());
                if nearest < 1.6 {
                    arrived = true;
                    break;
                }
            }
            if !arrived {
                bad += 1;
                println!("round {round}: from {from:?} to {to:?} ({long:.0} m), now {:?}, {nearest:.1} m away", g.guards[1].b.p);
            }
        }
        println!("{bad} did not arrive");
    }
}

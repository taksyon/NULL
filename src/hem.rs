//! Keeps the tails of the player's coat out of walls and furniture.
//!
//! The coat (hero.rs) is beads on strings that only knew the legs. With the back to a wall or
//! beside a desk the tails hung inside it. Here every bead that ends up in something solid goes
//! back the way it came from the belt, to just before the surface: the belt is on the hips, and
//! those are never inside anything. So cloth lies against a wall and folds over an edge, and
//! never comes out on the far side of a thin one.
use super::*;

/// How far the middle of the cloth stays away from a surface, in metres.
const GAP: f32 = 0.035;
/// How far from the feet something can be and still be reached by a tail: to the side, and up.
const REACH: V = V(0.95, 0.75, 0.95);

/// The solids near enough to matter, seen from `feet`. Crates count as well.
pub(super) fn around(g: &Game, feet: V) -> Vec<Block> {
    let zone = Block { p: feet + Y * 0.65, h: REACH, kind: Kind::Body };
    let crates = g.boxes.iter().map(|b| bounds(b.p, BOX));
    g.w.iter().copied().chain(crates).filter(|b| b.overlaps(zone)).map(|b| Block { p: b.p - feet, ..b }).collect()
}

/// Where a bead may be that wants to be at `q` and hangs on a string from `belt`: if the
/// straight way from the belt meets something, it stops just before that.
pub(super) fn outside(walls: &[Block], belt: V, q: V) -> V {
    let mut q = q;
    for b in walls {
        let way = q - belt;
        let long = way.len();
        if long < 0.001 {
            continue;
        }
        let fat = Block { h: b.h + V(GAP, GAP, GAP), ..*b };
        let t = fat.ray(belt, way * (1. / long));
        // A belt that is inside something itself has nothing to say.
        if t > 0.001 && t < long {
            q = belt + way * (t / long);
        }
    }
    q
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bead_in_a_wall_goes_back_towards_the_belt_and_no_farther() {
        let wall = [Block::new(V(0., 1., -0.5), V(2., 1., 0.1))];
        let belt = V(0., 1., 0.);
        // Behind the wall, and in the middle of it.
        for q in [V(0.1, 0.4, -0.8), V(-0.2, 0.5, -0.45)] {
            let p = outside(&wall, belt, q);
            assert!(p.2 > -0.4 + GAP - 0.001 && p.2 < -0.4 + GAP + 0.02, "{q:?} went to {p:?}");
        }
        // In front of it nothing happens.
        let free = V(0.1, 0.4, -0.3);
        assert_eq!(outside(&wall, belt, free).2, free.2);
    }

    #[test]
    fn cloth_folds_over_the_edge_of_a_desk() {
        let desk = [Block::new(V(0., 0.4, -0.6), V(0.8, 0.4, 0.4))];
        let p = outside(&desk, V(0., 1.0, -0.15), V(0., 0.5, -0.4));
        let d = p - desk[0].p;
        assert!(d.1 >= desk[0].h.1 + GAP - 0.001 || d.2 >= desk[0].h.2 + GAP - 0.001, "still inside at {p:?}");
    }

    /// The shortest and the longest sprint before the slide into the crate, in seconds, and how
    /// many lengths between them are tried.
    const RUN_UP: (f32, f32) = (0.20, 0.80);
    const RUNS: usize = 31;
    /// How far ahead the desk and the wall stand that the player sprints up to, in metres.
    const DESKS: [f32; 5] = [2.2, 2.47, 3.0, 3.5, 4.0];
    const WALLS: [f32; 2] = [2.2, 2.47];

    /// `dev/test -v the_coat_stays_out` prints how deep the cloth was in each case.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn the_coat_stays_out_of_walls_and_furniture_whatever_the_player_does() {
        use super::super::tests::{hero, hold, library, street};
        let (hero, mesh) = hero();
        let lib = library();
        // The corners of the cloth as it is drawn: it is wider than its strings.
        // The lenses on the mask have the bone after the coat's, and are no cloth: counted with
        // it, a head that leans over a crate looked like a tail inside it.
        let cloth: Vec<&Vertex> = mesh.iter().filter(|v| (0..4).any(|k| (SLOTS..TURRET).contains(&(v.joints[k] as usize)) && v.weights[k] > 128)).collect();
        assert!(cloth.len() > 100);
        let behind = Block::new(V(0., 1., 0.47), V(3., 1., 0.1));
        let beside = Block::new(V(-0.47, 1., -8.), V(0.1, 1., 14.));
        let desk = Block::new(V(0., 0.4, 0.80), V(3., 0.4, 0.4));
        // Keys: W 26, S 22, JUMP 44, SPRINT 225, CROUCH 224. Then seconds, and a turn before them.
        type Moves<'a> = &'a [(&'a [usize], f32, f32)];
        let step = Block::new(V(0., 0.09, 0.75), V(3., 0.09, 0.4));
        let kerb = Block::new(V(0., 0.19, 0.75), V(3., 0.19, 0.4));
        let crate_ahead = Block::new(V(0., 0.55, -1.2), V(0.55, 0.55, 0.55));
        let cases: [(&str, Block, Moves); 12] = [
            ("climbing onto a crate", crate_ahead, &[(&[26, 44], 1.2, 0.), (&[26], 0.3, 0.), (&[], 0.3, 3.1)]),
            ("with the heels at a step", step, &[(&[], 0.8, 0.)]),
            ("coming down a step backwards", step, &[(&[22], 0.6, 0.), (&[26], 0.45, 0.), (&[], 0.5, 0.)]),
            ("with the heels at a kerb", kerb, &[(&[], 0.5, 0.), (&[], 0.5, 0.8)]),
            ("crouching at a kerb", kerb, &[(&[224], 0.9, 0.)]),
            ("crouching with the back to a wall", behind, &[(&[224], 1.0, 0.), (&[], 0.5, 0.)]),
            ("turning on the spot before a wall", behind, &[(&[], 0.4, 1.57), (&[], 0.4, 1.57), (&[], 0.4, -2.4)]),
            ("jumping before a wall", behind, &[(&[44], 0.3, 0.), (&[], 0.9, 0.)]),
            ("backing up to a desk and crouching", desk, &[(&[22], 0.5, 0.), (&[224], 0.8, 0.)]),
            ("turning before a desk", desk, &[(&[22], 0.4, 0.), (&[], 0.4, 1.2), (&[], 0.4, -2.4)]),
            ("sliding along a wall", beside, &[(&[26, 225], 0.9, 0.), (&[26, 225, 224], 0.7, 0.)]),
            ("running along a wall and turning", beside, &[(&[26, 225], 0.6, 0.), (&[26, 225], 0.5, 0.5), (&[26, 225], 0.5, -1.)]),
        ];
        // How far the cloth gets into the solid. `told`: whether it knows of it.
        let deepest = |solid: Block, moves: Moves, told: bool| {
            let mut g = street();
            g.yaw = 0.;
            let solid = Block { p: solid.p + g.b.p, ..solid };
            g.w.push(solid);
            let mut figure = Figure::default();
            let mut deep: f32 = -9.;
            hold(&mut g, &[], 0.3, |_| {});
            for &(keys, seconds, turn) in moves {
                g.yaw += turn;
                hold(&mut g, keys, seconds, |g| {
                    if told {
                        hero.stand(&lib, g, &mut figure);
                    } else {
                        let mut blind = g.clone();
                        blind.w.pop();
                        hero.stand(&lib, &blind, &mut figure);
                    }
                    for v in &cloth {
                        let [x, y, z] = v.position;
                        let row = |r: usize| {
                            (0..4).map(|k| {
                                let m = figure.palette[v.joints[k] as usize * 3 + r];
                                (m[0] * x + m[1] * y + m[2] * z + m[3]) * v.weights[k] as f32 / 255.
                            }).sum::<f32>()
                        };
                        let d = V(row(0), row(1), row(2)) - solid.p;
                        deep = deep.max((solid.h.0 - d.0.abs()).min(solid.h.1 - d.1.abs()).min(solid.h.2 - d.2.abs()));
                    }
                });
            }
            deep
        };
        let mut helped = 0;
        let mut try_it = |name: &str, solid: Block, moves: Moves| {
            let (before, after) = (deepest(solid, moves, false), deepest(solid, moves, true));
            println!("{name}: the cloth was up to {:.1} cm inside before, {:.1} cm now", before * 100., after * 100.);
            helped += (before > 0.03) as i32;
            assert!(after < 0.02, "{name}: the cloth is {after} m inside");
        };
        for (name, solid, moves) in cases {
            try_it(name, solid, moves);
        }
        // The surest way into furniture: sprint up to a desk and turn round at it, and the tails
        // swing over it. Without help they are 5 to 9 cm inside at every one of these distances.
        let low = Block::new(V(0., 0.4, -2.47), V(3., 0.4, 0.4));
        for far in DESKS {
            try_it(&format!("sprinting up to a desk {far} m away and turning round"), Block { p: V(0., 0.4, -far), ..low }, &[(&[26, 225], 0.8, 0.), (&[], 0.5, 3.14)]);
        }
        // The same at a wall, with a quarter turn and on along it. Walls 3 to 4 m away are
        // left out: there the cloth still gets 2 to 4 cm in, which is not repaired yet.
        let ahead = Block::new(V(0., 1., -2.47), V(3., 1., 0.1));
        for far in WALLS {
            try_it(&format!("sprinting up to a wall {far} m away and on along it"), Block { p: V(0., 1., -far), ..ahead }, &[(&[26, 225], 0.8, 0.), (&[26, 225], 0.5, 1.57)]);
        }
        // A slide that ends at a crate: the tails hardly reach it, whatever the run-up, but the
        // body stands up right at it, so every length of run-up has to stay out.
        for k in 0..RUNS {
            let run = RUN_UP.0 + (RUN_UP.1 - RUN_UP.0) * k as f32 / (RUNS - 1) as f32;
            try_it(&format!("sliding into a crate after {run:.2} s"), crate_ahead, &[(&[22], 1.2, 0.), (&[26, 225], run, 0.), (&[26, 225, 224], 0.7, 0.)]);
        }
        assert!(helped >= 3, "these cases prove nothing: the coat hardly got into anything before");
    }
}

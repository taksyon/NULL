//! Small errands: three people of the lower half get one more thing to do than stand, sit or pass by.
//!
//! Everybody else in the street, the camp and the offices has a place and keeps it. These three
//! get a reason to walk, and each walk shows what the place is for. They stay ordinary people
//! with ordinary posts, so every rule about people holds for them as it is.
use super::*;
use crate::motion::Act;
use level::{Level, Post};

/// Who goes: where that person stands in the lists of level.rs and crowd.rs, and how long from now on.
pub const WATCHER: (V, f32) = (V(3.5, 0., -23.2), 22.);
pub const CLERK: (V, f32) = (V(9.5, level::FLOOR[1], -44.6), 30.);
pub const SQUATTER: (V, f32) = (V(-27.4, UNDER, -13.6), 20.);

/// Called when everybody has a place. Nobody is added: the city has as many people as it can carry.
pub fn populate(l: &mut Level) {
    use Act::*;
    let [lobby, offices, ..] = level::FLOOR;
    let mut send = |(home, wait): (V, f32), stops: &[(f32, f32, f32, (f32, f32), f32, Act)]| {
        let who = l.cast.iter_mut().find(|s| s.role == Role::Civilian && s.route.len() == 1 && (s.route[0].p - home).len() < 0.05).expect("somebody has moved: errands.rs has to follow");
        who.route[0].wait = wait;
        who.route.extend(stops.iter().map(|&(x, y, z, (fx, fz), wait, act)| Post { p: V(x, y, z), face: V(fx, 0., fz).unit(), wait, act }));
    };
    // The street: one of the watch cannot stand the rain any longer. He steps inside the front
    // doors, where the umbrella comes down by itself (crowd.rs), looks back at the others, and
    // goes out again before the guard asks what he wants.
    send(WATCHER, &[(1.25, lobby, -35.7, (0.1, 1.), 9., Idle)]);
    // The offices: files come out of the cabinet, are sorted at the table and go to the cart
    // with the post for people who have left. Forty used to do this.
    send(CLERK, &[
        (12.6, offices, -44.9, (0., -1.), 9., Browse),
        (0.3, offices, -38.9, (0., -1.), 11., Work),
        (5.0, offices, -41.4, (0., -1.), 5., Idle),
    ]);
    // The camp: washing at the tub, then warm hands at the drum at the other end of the platform.
    let fire = hearth::HEARTHS[2];
    send(SQUATTER, &[
        (-34.4, UNDER, -10.2, (0., -1.), 16., Work),
        (fire.0 - 0.9, UNDER, fire.2 + 0.6, (0.9, -0.6), 18., Work),
    ]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_runs_an_errand_gets_from_every_stop_to_the_next() {
        let l = level::level();
        let mut errands = 0;
        for s in l.cast.iter().filter(|s| s.role == Role::Civilian && s.route.len() > 1 && [WATCHER, CLERK, SQUATTER].iter().any(|w| (s.route[0].p - w.0).len() < 0.05)) {
            for (i, a) in s.route.iter().enumerate() {
                let b = &s.route[(i + 1) % s.route.len()];
                assert!(l.nav.path(a.p, b.p).is_some(), "no way from {:?} to {:?}", a.p, b.p);
            }
            errands += 1;
        }
        assert_eq!(errands, 3);
    }

    #[test]
    fn within_two_minutes_each_of_them_has_been_at_every_stop_and_done_there_what_the_stop_is_for() {
        let l = level::level();
        let mut g = Game::new();
        g.menu = false;
        // The player is far away, so nobody has a reason to leave the routine.
        (g.b.p, g.b.ground) = (V(0., 60., 60.), true);
        let who: Vec<usize> = (0..g.guards.len()).filter(|&i| [WATCHER, CLERK, SQUATTER].iter().any(|w| (l.cast[g.guards[i].spawn].route[0].p - w.0).len() < 0.05)).collect();
        assert_eq!(who.len(), 3);
        let mut done: Vec<Vec<bool>> = who.iter().map(|&i| vec![false; l.cast[g.guards[i].spawn].route.len()]).collect();
        for _ in 0..120 * 120 {
            g.tick(1. / 120., &[0; 512]);
            for (n, &i) in who.iter().enumerate() {
                let b = &g.guards[i];
                for (k, post) in l.cast[b.spawn].route.iter().enumerate() {
                    // The clerk sits at the first stop, a little beside the post.
                    done[n][k] |= (b.b.p - post.p).flat().len() < 1.4 && (b.motion.act == post.act || k == 0);
                }
            }
        }
        assert!(done.iter().flatten().all(|d| *d), "{done:?}");
        // And none of it has worried anybody.
        assert!(who.iter().all(|&i| g.guards[i].mind == Mind::Routine), "{who:?}");
        println!("they are the people number {who:?}");
    }
}

//! Ordinary people: where they are, when they open an umbrella, and how to hide
//! among them.
//!
//! The street below the tower is full of them, and in front of the main doors some
//! hold a silent watch for relatives who went in and did not come back. Nobody out
//! there cares about one more hood in the rain. Standing or walking with two or
//! more calm people makes the player much harder to pick out, until something
//! happens that empties the street.
use super::*;
use crate::motion::{Act, Look};
use Act::{Idle, Talk, Walk, Work};

/// How close the others must be to count, and how many it takes.
const ELBOW: f32 = 2.7;
const ENOUGH: usize = 2;
/// Faster than this nobody blends in.
const HASTE: f32 = 5.6;

/// Where the lights and pictures of the watch stand.
pub const VIGIL: V = V(-5.2, 0., -24.6);

/// Add everybody who is only here to live here. Routes are lists of (x, z).
pub fn populate(l: &mut Level) {
    let mut n = 0u8;
    let cast = &mut l.cast;
    let mut add = |look: Look, y: f32, stops: &[(f32, f32)], face: (f32, f32), wait: f32, act: Act| {
        let route = stops
            .iter()
            .map(|&(x, z)| Post { p: V(x, y, z), face: V(face.0, 0., face.1).unit(), wait, act })
            .collect();
        cast.push(Spawn { role: Role::Civilian, look, route });
    };
    // Every face in the street is a different one for as long as they last.
    let mut next = || {
        n = n.wrapping_add(1);
        Look::Civilian(n.wrapping_mul(5).wrapping_add(6))
    };

    // --- The night market ---
    // Sellers behind their stalls.
    for (i, (x, z, way)) in [
        (29.75, 15.6, -1.),
        (22.45, 10.7, 1.),
        (29.75, 3.6, -1.),
        (22.45, -2.6, 1.),
        (29.75, -7.8, -1.),
        (22.45, -13.9, 1.),
    ]
    .into_iter()
    .enumerate()
    {
        // Two of them came straight from another job.
        let look = if i % 3 == 0 { Look::Worker(i as u8 + 4) } else { Look::Civilian(i as u8 * 2 + 41) };
        add(look, 0., &[(x, z)], (way, 0.1), 90., Work);
    }
    // Customers.
    for (x, z, way) in [(27.4, 14.9, 1.), (24.9, 8.7, -1.), (27.3, -6.9, 1.), (24.8, -13.1, -1.), (27.4, 5.3, 1.)] {
        add(next(), 0., &[(x, z)], (way, 0.2), 90., if z > 6. { Talk } else { Idle });
    }
    // Looking out over the edge of the city.
    for (x, z) in [(30.4, -3.6), (30.5, 8.), (30.5, 9.1), (30.5, -14.4)] {
        add(next(), 0., &[(x, z)], (1., if z > 8.5 { -0.8 } else { 0.1 }), 90., if z > 8.5 { Talk } else { Idle });
    }
    // A knot of people at the closed gate.
    for (x, z, fx, fz) in [(24.4, -20.8, 1., 0.3), (25.6, -21.3, -0.6, 1.), (25.3, -19.9, -0.4, -1.)] {
        add(next(), 0., &[(x, z)], (fx, fz), 90., Talk);
    }
    // Passers-by. They stop at the stalls and at the railing.
    for stops in [
        &[(25.2, 20.4), (27.3, 1.), (24.9, -18.2)][..],
        &[(27.2, -18.6), (24.9, -5.8), (26.4, 12.4)][..],
        &[(24.9, 6.4), (27.5, -4.6)][..],
        &[(30.2, -17.2), (25.4, -6.2), (30.1, 0.8)][..],
        &[(26.6, 18.6), (22.6, 6.6), (30., 12.3)][..],
    ] {
        add(next(), 0., stops, (0.4, 1.), 14., Idle);
    }

    // --- Around the fires (hearth.rs) ---
    // Hands over the coals, a chair, and somebody who only came to talk.
    let [east, west, below] = hearth::HEARTHS;
    for (fire, x, z, act) in [
        (east, 0.95, -0.5, Work), (east, -0.35, 1.05, Work), (east, -1.55, -0.15, Talk),
        (west, -0.85, -0.8, Work),
        (below, 0.75, 0.8, Work),
    ] {
        add(next(), fire.1, &[(fire.0 + x, fire.2 + z)], (-x, -z), 90., act);
    }
    add(next(), 0., &[(24.6, -69.2)], (0.6, 1.), 90., Act::Sit);

    // --- The watch in front of the tower ---
    // Two loose rows that leave the way to the doors free.
    for (x, z) in [
        (-6.6, -23.3),
        (-5.2, -22.9),
        (-3.7, -23.5),
        (3.5, -23.2),
        (5., -23.6),
        (6.5, -22.8),
        (-7.4, -21.9),
        (-6., -21.6),
        (6., -21.5),
    ] {
        add(next(), 0., &[(x, z)], (-x * 0.05, -1.), 90., Idle);
    }

    l.lamps.push(Lamp {
        p: VIGIL + Y * 0.34,
        color: 0xff8a3a,
        reach: 5.,
        power: 0.55,
        circuit: Circuit::Street,
        min: V(-12., -0.2, -31.),
        max: V(2., 3., -21.),
        form: Form::Bulb,
        flicker: level::FLAME,
    });

    // --- The station ---
    // The squatters have company.
    for (x, z, fx, fz, act) in [
        (-34., -21.9, 0., 1., Work),
        (-34.4, -18.4, 0.1, -1., Talk),
        (-27.2, -9.4, 1., 0.2, Idle),
        (-27.4, -13.6, 0.4, 1., Idle),
    ] {
        add(next(), UNDER, &[(x, z)], (fx, fz), 90., act);
    }

    // --- Inside the tower ---
    let [g, o, _, _, gar, _] = FLOOR;
    // Waiting at the front desk.
    add(Look::Executive(2), g, &[(-1.1, -42.)], (0.1, -1.), 90., Talk);
    add(next(), g, &[(1.5, -41.7)], (-0.2, -1.), 90., Idle);
    add(Look::Executive(3), g, &[(-10.5, -37.2), (8.4, -36.4), (12.6, -42.)], (0.2, 1.), 18., Idle);
    // A word at the railing, and a late meeting.
    add(Look::Worker(2), o, &[(-1.3, -45.2)], (0.6, -1.), 90., Talk);
    add(Look::Executive(4), o, &[(-0.2, -45.3)], (-0.8, -1.), 90., Idle);
    add(Look::Executive(6), o, &[(14.6, -57.)], (-0.2, 1.), 90., Talk);
    add(Look::Executive(7), o, &[(13.2, -56.6)], (0.6, 0.6), 90., Idle);
    // The better sort of guest, among the plants.
    for (i, (x, z, fx, fz)) in [(-4.6, -36.9, 1., 0.3), (-3.4, -36.4, -1., -0.2), (5.2, -36.6, 0.4, 1.), (6.4, -37.2, -0.6, 1.)]
        .into_iter()
        .enumerate()
    {
        add(Look::Executive(i as u8 + 8), gar, &[(x, z)], (fx, fz), 90., if i % 2 == 0 { Talk } else { Idle });
    }
}

impl Game {
    /// Umbrellas go up in the rain and down everywhere else, for whoever walks or
    /// stands calmly and brought one.
    pub fn umbrella(&mut self, i: usize, dt: f32) {
        let g = &self.guards[i];
        let own = matches!(g.look, Look::Civilian(_) | Look::Executive(_)) && chance(g.spawn as u32 * 31) < 0.8;
        let calm = matches!(g.motion.act, Idle | Walk | Talk | Act::Alert) && g.up();
        let wet = own && calm && self.zone_at(g.b.p + Y).map_or(1., |z| z.open) > 0.6 && !level::eastside::dry(g.b.p);
        let m = &mut self.guards[i].motion;
        // Dropped faster than opened.
        let pace = if wet { 1.8 } else { -4. };
        m.umbrella = (m.umbrella + pace * dt).clamp(0., 1.);
    }
    /// Whether the player disappears among the people around right now.
    pub fn among_people(&self) -> bool {
        let near = |g: &&Guard| {
            let to = g.b.p - self.b.p;
            g.civilian() && g.up() && g.mind == Mind::Routine && to.flat().len() < ELBOW && to.1.abs() < 1.2
        };
        self.menace <= 0.
            && self.carry.is_none()
            && self.grab.is_none()
            && self.b.ground
            && self.b.v.flat().len() < HASTE
            && self.guards.iter().filter(near).count() >= ENOUGH
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait(g: &mut Game, seconds: f32) {
        for _ in 0..(seconds * 120.) as i32 {
            g.tick(1. / 120., &[0; 512]);
        }
    }
    #[test]
    fn the_city_is_full_of_people_who_can_stand_where_they_do() {
        let l = level();
        let people = l.cast.iter().filter(|s| matches!(s.role, Role::Civilian | Role::Scientist | Role::Subject)).count();
        let staff = l.cast.len() - people - 1;
        // The buildings along the approach have people of their own.
        assert!((50..=130).contains(&people), "{people} civilians");
        assert!((35..=60).contains(&staff), "{staff} opponents");
        // Nobody drifts off or sinks through the floor, and routes can be walked.
        let mut g = Game::new();
        g.menu = false;
        g.b.p = V(0., 60., 60.);
        g.b.ground = true;
        wait(&mut g, 6.);
        for b in g.guards.iter().filter(|b| b.role == Role::Civilian) {
            let route = &l.cast[b.spawn].route;
            if route.len() == 1 {
                let off = (b.b.p - route[0].p).len();
                assert!(off < if b.seated > 0. { 1.35 } else { 0.75 }, "{:?} moved {off} m from {:?}", b.look, route[0].p);
            } else {
                for pair in route.windows(2) {
                    assert!(l.nav.connected(pair[0].p, pair[1].p), "{:?}", pair[0].p);
                }
            }
        }
    }
    #[test]
    fn umbrellas_open_in_the_rain_and_close_in_a_panic() {
        let mut g = Game::new();
        g.menu = false;
        wait(&mut g, 2.);
        let open = |g: &Game| g.guards.iter().filter(|b| b.motion.umbrella > 0.9).count();
        assert!(open(&g) > 15, "{}", open(&g));
        assert!(g.guards.iter().all(|b| b.motion.umbrella == 0. || b.b.p.1 < 4.5 && b.b.p.1 > -1.));
        for i in 0..g.guards.len() {
            if g.guards[i].civilian() {
                g.panic(i, g.guards[i].b.p + X);
            }
        }
        wait(&mut g, 1.);
        assert!(open(&g) < 3, "{}", open(&g));
    }
    #[test]
    fn a_crowd_hides_the_player() {
        let mut g = Game::new();
        g.menu = false;
        g.boxes.clear();
        let at = V(25., 0., -10.);
        g.b = body(at);
        g.b.ground = true;
        let guard = g.guards.iter().position(|b| b.role == Role::Guard).unwrap();
        g.guards[guard].b.p = at + Z * 5.;
        g.guards[guard].face = Z * -1.;
        // Send everybody else away, then bring two people back.
        for i in 0..g.guards.len() {
            if i != guard {
                g.guards[i].b.p = V(0., 80., i as f32 * 2.);
            }
        }
        g.light = 1.;
        g.mingled = g.among_people();
        assert!(!g.mingled);
        let scene = g.scene();
        let alone = g.notice(guard, &scene);
        let two: Vec<usize> = (0..g.guards.len()).filter(|&i| g.guards[i].role == Role::Civilian).take(2).collect();
        for (k, &i) in two.iter().enumerate() {
            g.guards[i].b.p = at + X * (k as f32 * 3. - 1.5);
        }
        g.mingled = g.among_people();
        assert!(g.mingled);
        let hidden = g.notice(guard, &scene);
        assert!(alone > 0. && hidden < alone * 0.4, "{alone} {hidden}");
        // Not after drawing blood, and not at a run.
        g.menace = 3.;
        assert!(!g.among_people());
        g.menace = 0.;
        g.b.v = X * 8.;
        assert!(!g.among_people());
    }
}

//! Rats. They mind their own business, which is mostly finding food at the foot
//! of a wall, and run for their hole when somebody comes close or makes a noise.
//!
//! They change nothing about the mission: guards have long stopped noticing them.
//! But a rat that bolts in the dark ahead tells you that somebody else is there.
//!
//! Each rat lives on a trail, a line of points along a wall. The last point is its
//! hole. A rat only ever moves back and forth along its trail, so it needs no path
//! finding and can never run through a wall (the test below checks the trails).
use super::*;
use std::f32::consts::{PI, TAU};

/// (height of the floor, points as x and z). The last point is the hole.
type Trail = (f32, &'static [(f32, f32)]);
pub const TRAILS: &[Trail] = &[
    // The station: along the kiosk, along the edge, and the squat.
    (UNDER, &[(-32.0, -13.2), (-32.2, -16.4), (-32.2, -19.0), (-32.4, -22.6), (-35.2, -22.8), (-37.4, -22.6)]),
    (UNDER, &[(-25.6, -20.6), (-25.7, -14.0), (-25.7, -8.0), (-26.4, -3.6), (-29.0, 0.1)]),
    (UNDER, &[(-34.4, -11.6), (-35.6, -12.4), (-37.3, -12.5)]),
    // Maintenance corridor and generator hall.
    (UNDER, &[(-26.55, -34.2), (-26.55, -40.7), (-27.2, -41.2)]),
    (UNDER, &[(-8.1, -53.2), (-8.2, -54.6), (-3.0, -54.55), (4.9, -54.6), (5.1, -55.7)]),
    (UNDER, &[(-10.3, -36.6), (-8.0, -36.6), (-5.0, -36.75), (-3.62, -36.5)]),
    // The west alley, between the bins.
    (0., &[(-27.6, -13.4), (-27.7, -16.4), (-27.6, -20.2), (-28.6, -20.3), (-29.4, -21.0)]),
    (0., &[(-20.6, -44.0), (-20.2, -47.6), (-19.1, -50.0)]),
    (0., &[(-20.4, -66.6), (-20.6, -63.6), (-20.4, -61.9), (-19.1, -61.8)]),
    // The night market lives on noodles, and so do they.
    (0., &[(24.7, 12.0), (24.6, 8.0), (23.0, 7.9), (22.6, 3.0), (20.0, 1.6)]),
    (0., &[(29.0, -13.6), (29.2, -18.0), (29.4, -22.6)]),
];

data! {
    struct Rat {
        /// Which of the trails above.
        trail: usize,
        /// Metres along it, where it wants to be, and how fast it is going there.
        at: f32,
        goal: f32,
        pace: f32,
        /// Seconds of sniffing before the next idea.
        wait: f32,
        /// Seconds it stays in its hole.
        hidden: f32,
        /// Position, heading (0 looks south) and phase of its legs.
        p: V,
        turn: f32,
        legs: f32,
        dead: bool,
        /// Changes with every decision, so that they differ from each other.
        luck: u32,
    }
}

/// How close somebody may come, walking and creeping.
const SHY: f32 = 3.4;
const SHY_OF_CREEPING: f32 = 1.7;
/// Metres per second in fear.
const FLIGHT: f32 = 3.6;

/// Total length of a trail.
fn span(trail: usize) -> f32 {
    TRAILS[trail].1.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum()
}
/// The point `at` metres along a trail, and the way it leads there.
fn along(trail: usize, mut at: f32) -> (V, V) {
    let (y, points) = TRAILS[trail];
    let mut end = (O, Z);
    for w in points.windows(2) {
        let (a, b) = (V(w[0].0, y, w[0].1), V(w[1].0, y, w[1].1));
        let long = (b - a).len();
        let way = (b - a).unit();
        if at <= long {
            return (a + way * at.max(0.), way);
        }
        at -= long;
        end = (b, way);
    }
    end
}

/// One rat for every trail, two where there is most to eat.
pub fn litter() -> Vec<Rat> {
    let mut rats = Vec::new();
    for trail in 0..TRAILS.len() {
        for n in 0..1 + (trail % 3 == 0) as u32 {
            let luck = trail as u32 * 977 + n * 131 + 5;
            let at = span(trail) * 0.75 * chance(luck);
            let (p, way) = along(trail, at);
            rats.push(Rat {
                trail,
                at,
                goal: at,
                pace: 0.,
                wait: 4. * chance(luck + 1),
                hidden: 0.,
                p,
                turn: way.0.atan2(way.2),
                legs: 0.,
                dead: false,
                luck,
            });
        }
    }
    rats
}

impl Game {
    /// One tick for every rat in reach of the player's senses.
    pub fn vermin(&mut self, dt: f32) {
        let mut rats = std::mem::take(&mut self.rats);
        for r in &mut rats {
            if !r.dead && (r.p - self.b.p).len() < 45. {
                self.scurry(r, dt);
            }
        }
        self.rats = rats;
    }

    fn scurry(&mut self, r: &mut Rat, dt: f32) {
        let me = (r.p - self.b.p).len();
        let creeping = self.crouch || self.b.v.flat().len() < 0.3;
        let feet = |p: V, reach: f32| (p.1 - r.p.1).abs() < 1.5 && (p - r.p).len() < reach;
        let someone = feet(self.b.p, if creeping { SHY_OF_CREEPING } else { SHY })
            || self.guards.iter().any(|g| g.up() && feet(g.b.p, SHY * 0.7));
        if r.hidden > 0. {
            // It comes out again once the coast is clear.
            r.hidden -= dt;
            if r.hidden <= 0. && (someone || me < 5.) {
                r.hidden = 3.;
            }
            return;
        }
        let noise = self.noise.iter().any(|(p, radius)| *radius > 3.5 && (*p - r.p).len() < radius * 0.8);
        let hole = span(r.trail);
        r.luck = r.luck.wrapping_mul(16807).wrapping_add(11) % 1_000_003;
        if (someone || noise) && r.pace < FLIGHT {
            r.goal = hole;
            r.pace = FLIGHT;
            r.wait = 0.;
            if me < 18. {
                self.sounds.push(Cue::Patter(r.p));
                if chance(r.luck) < 0.6 {
                    self.sounds.push(Cue::Squeak(r.p));
                }
            }
        }
        let far = r.goal - r.at;
        if far.abs() < 0.03 {
            if r.pace >= FLIGHT && r.at > hole - 0.1 {
                r.hidden = 7. + 9. * chance(r.luck);
                r.pace = 0.;
                r.goal = hole - 1.;
                return;
            }
            // Sniff around, then go a little way in either direction.
            r.pace = 0.;
            r.wait -= dt;
            if r.wait <= 0. {
                let hop = (chance(r.luck + 1) - 0.5) * 5.;
                r.goal = (r.at + hop).clamp(0., hole - 0.6);
                r.pace = 0.8 + 0.9 * chance(r.luck + 2);
                r.wait = 0.4 + 4. * chance(r.luck + 3).powi(2);
                if me < 9. && chance(r.luck + 4) < 0.12 {
                    self.sounds.push(Cue::Squeak(r.p));
                }
            }
            return;
        }
        let step = (r.pace * dt).min(far.abs()) * far.signum();
        r.at += step;
        let (p, way) = along(r.trail, r.at);
        let way = way * far.signum();
        r.p = p;
        r.legs += step.abs() * 26.;
        // Turn quickly, but not at once.
        let mut turn = way.0.atan2(way.2) - r.turn;
        while turn > PI {
            turn -= TAU;
        }
        while turn < -PI {
            turn += TAU;
        }
        r.turn += turn * (14. * dt).min(1.);
    }

    /// Did the blade or a shot from `e` along `d` catch a rat? `reach` is where
    /// it hits something solid.
    pub fn exterminate(&mut self, e: V, d: V, reach: f32, blade: bool) {
        for i in 0..self.rats.len() {
            let r = &self.rats[i];
            let v = r.p + Y * 0.05 - e;
            let far = v.dot(d);
            // The blade sweeps, a bolt does not.
            let miss = (v - d * far).len();
            let close = if blade { v.len() < 2.3 && miss < 0.55 } else { far < reach + 0.3 && miss < 0.13 };
            if far > 0. && close && !r.dead && r.hidden <= 0. {
                self.rats[i].dead = true;
                let p = self.rats[i].p;
                self.sounds.push(Cue::Squeak(p));
                return;
            }
        }
        // Somebody left a toy in the sump. It squeaks as well.
        let v = duck(self.clock) - e;
        let far = v.dot(d);
        if far > 0. && far < reach + 0.4 && (v - d * far).len() < 0.2 {
            self.sounds.push(Cue::Squeak(duck(self.clock)));
        }
    }
}

/// A rubber duck, adrift in the flooded sump of the generator hall.
pub fn duck(clock: f32) -> V {
    let t = clock * 0.05;
    let bob = 0.012 * (clock * 1.7).sin();
    V(8.6 + 1.3 * t.sin(), level::plans::under::SUMP_WATER - 0.07 + bob, -41.2 + 1.5 * (t * 1.37).cos())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trails_are_clear() {
        let l = level();
        let mut wrong = Vec::new();
        for (n, (y, points)) in TRAILS.iter().enumerate() {
            let long = span(n);
            assert!(long > 2. && points.len() > 1);
            for i in 0..=(long * 5.) as i32 {
                let (p, _) = along(n, i as f32 / 5.);
                let body = Block::new(p + Y * 0.07, V(0.03, 0.03, 0.03));
                if let Some(b) = l.w.iter().find(|b| b.overlaps(body)) {
                    let (a, z) = (b.p - b.h, b.p + b.h);
                    wrong.push(format!("{n} runs into {:?} {:.1}..{:.1} {:.1}..{:.1} at {:.1} {:.1}", b.kind, a.0, z.0, a.2, z.2, p.0, p.2));
                }
                let below = l.w.iter().any(|b| b.holds(V(p.0, y - 0.1, p.2)));
                if !below {
                    wrong.push(format!("{n} has no floor at {:.1} {:.1}", p.0, p.2));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn rats_flee_and_come_back() {
        let mut g = Game::new();
        g.guards.clear();
        let first = g.rats[0].p;
        g.b.p = first + V(1.0, 0., 0.);
        g.crouch = false;
        g.vermin(0.02);
        assert!(g.rats[0].pace >= FLIGHT || g.crouch || g.b.v.len() < 0.3);
        // A noise frightens it in any case.
        g.noise.push((first, 9.));
        g.vermin(0.02);
        g.noise.clear();
        assert_eq!(g.rats[0].pace, FLIGHT);
        for _ in 0..600 {
            g.vermin(0.02);
        }
        assert!(g.rats[0].hidden > 0.);
        // Nobody around: it looks for food again.
        g.b.p = first + V(20., 0., 0.);
        for _ in 0..1000 {
            g.vermin(0.02);
        }
        assert!(g.rats[0].hidden <= 0.);
    }

    #[test]
    fn a_blade_catches_what_is_close() {
        let mut g = Game::new();
        let p = g.rats[0].p;
        g.exterminate(p + V(1., 1.2, 0.), V(-1., -1.2, 0.).unit(), 80., false);
        assert!(g.rats[0].dead);
        assert!(!g.rats[3].dead);
    }
}

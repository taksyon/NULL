//! Flashlights: guards carry one on the shoulder and switch it on when it is too
//! dark to see, or when something made them curious.
//!
//! A beam is real light. Whoever stands in it is lit, so `light_at` counts it and
//! the player is recognised much faster there than in the dark next to it. It
//! also gives its owner away: the player can see from afar where somebody is
//! looking. Drones always fly with their searchlight on.
//!
//! This file decides who shines where. The picture is made by render/beams.rs,
//! which uses the same shape: the constants below are shared with torch.glsl.
use super::*;

/// Where the light ends, in metres.
pub const REACH: f32 = 15.;
/// Cosine of the angle at which the beam is still at full strength, and of the
/// one where it has faded out.
const INNER: f32 = 0.985;
const OUTER: f32 = 0.935;
/// A place darker than this makes a guard reach for the switch. Turning it off
/// again takes more light, so that nobody stands there flickering.
const GLOOM: f32 = 0.14;
const CLEAR: f32 = 0.26;

/// One flashlight that is on.
#[derive(Clone, Copy, Debug)]
pub struct Beam {
    pub p: V,
    pub dir: V,
    /// 0 off, 1 fully on.
    pub power: f32,
    /// Index of the owner in `Game::guards`.
    pub who: usize,
}
impl Beam {
    /// Share of the light that arrives at a point, if nothing is in the way.
    pub fn at(&self, p: V) -> f32 {
        let to = p - self.p;
        let far = to.len();
        if far > REACH || far < 0.01 {
            return 0.;
        }
        let edge = ((to.dot(self.dir) / far - OUTER) / (INNER - OUTER)).clamp(0., 1.);
        self.power * edge * edge * (3. - 2. * edge) * (1. - far / REACH).sqrt()
    }
}

impl Guard {
    /// Whether this character owns a light at all. Marksmen rely on staying
    /// unseen, and office staff never thought of bringing one.
    fn equipped(&self) -> bool {
        matches!(self.role, Role::Guard | Role::Enforcer | Role::Technician | Role::Warden | Role::Drone)
    }
    /// The flashlight, if it is on.
    pub fn beam(&self, who: usize) -> Option<Beam> {
        if self.torch < 0.02 {
            return None;
        }
        let side = V(-self.face.2, 0., self.face.0);
        let p = if self.role == Role::Drone {
            self.b.p + self.face * 0.36 - Y * 0.05
        } else {
            // Clipped to the left shoulder strap. It rocks a little with the steps.
            let step = self.gait.sway();
            self.b.p + Y * (1.44 + step.1) - side * 0.2 + self.face * 0.2
        };
        let sway = self.gait.sway().0 * 1.4;
        let (s, c) = self.tilt.sin_cos();
        let dir = (self.face * c + Y * s + side * sway).unit();
        Some(Beam { p, dir, power: self.torch, who })
    }
}

impl Game {
    /// Switch flashlights on and off and point them. Called once per tick.
    pub fn torches(&mut self, dt: f32) {
        for i in 0..self.guards.len() {
            // Looking around for lamps is not free, and nobody does it all the time.
            if self.guards[i].equipped() && (self.beat + i as u32 * 11).is_multiple_of(60) {
                let light = self.lamplight(self.guards[i].head(), &self.w);
                let g = &mut self.guards[i];
                g.gloom = light < if g.gloom { CLEAR } else { GLOOM };
            }
            let clock = self.clock;
            let g = &mut self.guards[i];
            let on = g.equipped()
                && g.up()
                && g.stun <= 0.
                && (g.role == Role::Drone
                    || match g.mind {
                        Mind::Suspicious | Mind::Investigate | Mind::Search | Mind::Combat => true,
                        Mind::Routine | Mind::Errand => g.gloom,
                        Mind::Flee | Mind::Cower => false,
                    });
            // An LED: on at once, with the briefest of ramps. Falling or being
            // jammed cuts it just as fast.
            let step = dt * if on { 9. } else { 14. };
            g.torch = (g.torch + if on { step } else { -step }).clamp(0., 1.);
            // Point it at what has their attention, else at the floor ahead.
            let eager = !matches!(g.mind, Mind::Routine | Mind::Errand);
            let want = if g.role == Role::Drone && !eager {
                -0.62
            } else if eager && g.attention > 0. {
                let to = g.focus - (g.b.p + Y * 1.44);
                to.1.atan2(to.flat().len().max(0.4)).clamp(-0.75, 0.95)
            } else if g.mind == Mind::Search && g.path.is_empty() {
                // Standing in the middle of a room, sweeping floor and rafters.
                0.12 + 0.42 * (clock * 1.1 + i as f32).sin()
            } else {
                // A bright pool on the floor, some five metres ahead.
                -0.27
            };
            g.tilt += (want - g.tilt) * (1. - (-6. * dt).exp());
        }
    }
    /// Every flashlight that is on.
    pub fn beams(&self) -> impl Iterator<Item = Beam> + '_ {
        self.guards.iter().enumerate().filter_map(|(i, g)| g.beam(i))
    }
    /// How brightly the flashlights light a point, 0 to 1.
    pub fn torchlight(&self, p: V, scene: &[Block]) -> f32 {
        self.beams()
            .map(|b| (b.at(p), b))
            .filter(|(light, b)| *light > 0.01 && visible(scene, b.p, p))
            .fold(0., |sum: f32, (light, _)| sum.max(light))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1. / 120.;

    /// A mission with one lonely guard at `p` who looks along +Z.
    fn sentry(p: V) -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(2);
        g.guards[0].b.p = V(0., -60., 0.);
        g.guards[1].b.p = p;
        g.guards[1].face = Z;
        g
    }
    #[test]
    fn a_beam_is_brightest_in_the_middle() {
        let b = Beam { p: O, dir: Z, power: 1., who: 0 };
        assert!(b.at(Z * 4.) > 0.8);
        assert!(b.at(V(1.3, 0., 4.)) < b.at(V(0.9, 0., 4.)));
        assert_eq!(b.at(V(4., 0., 4.)), 0.);
        assert_eq!(b.at(Z * -4.), 0., "nothing behind the lamp");
        assert_eq!(b.at(Z * (REACH + 1.)), 0.);
    }
    #[test]
    fn curious_guards_switch_on_and_light_the_player() {
        let mut g = sentry(V(0., 0., 9.));
        g.b.p = V(0., 0., 14.);
        let scene = g.w.clone();
        let dark = g.light_at(g.b.p + Y, &scene);
        g.guards[1].mind = Mind::Suspicious;
        g.guards[1].focus = g.b.p + Y;
        g.guards[1].attention = 2.;
        for _ in 0..90 {
            g.torches(DT);
        }
        assert_eq!(g.beams().count(), 1);
        let lit = g.light_at(g.b.p + Y, &scene);
        assert!(lit > dark + 0.3, "{dark} -> {lit}");
        // Asleep, the light goes out with its owner.
        g.guards[1].sleep = true;
        for _ in 0..20 {
            g.torches(DT);
        }
        assert_eq!(g.beams().count(), 0);
    }
    #[test]
    fn walls_stop_the_beam() {
        let mut g = sentry(V(0., 0., 9.));
        g.guards[1].torch = 1.;
        let p = V(0., 1.2, 14.);
        assert!(g.torchlight(p, &g.w) > 0.3);
        let mut walled = g.w.clone();
        walled.push(Block { p: V(0., 1.5, 12.), h: V(2., 1.5, 0.1), kind: Kind::Concrete });
        assert_eq!(g.torchlight(p, &walled), 0.);
    }
    #[test]
    fn a_power_cut_brings_out_the_flashlights() {
        // Everyone on the office floor: dark while the lamps are off, not before.
        let count = |g: &Game| g.beams().filter(|b| (b.p.1 - 7.4).abs() < 1.6 && b.p.2 < -34.).count();
        let mut g = Game::new();
        g.menu = false;
        for _ in 0..2 * 60 {
            g.beat += 1;
            g.torches(DT);
        }
        let before = count(&g);
        g.power[Circuit::Offices as usize] = false;
        for _ in 0..2 * 60 {
            g.beat += 1;
            g.torches(DT);
        }
        assert!(count(&g) > before, "{before} -> {}", count(&g));
    }
}

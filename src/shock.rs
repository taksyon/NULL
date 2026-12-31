//! Shock waves: what Impulse, explosions and EMP rounds leave in the air for a moment.
//!
//! Only for the eye. Who is thrown about, and how far, is decided in abilities.rs
//! at the instant it happens. This file remembers where and when, and blasts.rs
//! draws it.
use super::*;

data! {
    enum Blow {
        /// Impulse, away from the player.
        Push,
        /// Impulse with Undertow: towards the player.
        Pull,
        /// An explosion, in all directions.
        Fire,
        /// The electromagnetic round.
        Pulse,
        /// Something heavy coming down: only dust.
        Thud,
    }
}
data! {
    /// One wave on its way.
    #[derive(Copy, Debug, PartialEq)]
    struct Wave {
        p: V,
        /// The way it went. Only Impulse has a direction.
        d: V,
        kind: Blow,
        /// Seconds since it began.
        age: f32,
    }
}
/// How long each kind can be seen: dust and smoke included.
pub const PUSH: f32 = 0.9;
pub const BOOM: f32 = 2.6;
pub const PULSE: f32 = 0.75;
/// How long the picture shakes in front of whoever is close.
const RIPPLE: f32 = 0.34;

impl Game {
    pub fn shock(&mut self, p: V, d: V, kind: Blow) {
        // A chain of barrels should not fill a list without end.
        if self.waves.len() > 11 {
            self.waves.remove(0);
        }
        self.waves.push(Wave { p, d, kind, age: 0. });
    }
    pub fn spread(&mut self, dt: f32) {
        for w in &mut self.waves {
            w.age += dt;
        }
        self.waves.retain(|w| {
            w.age < match w.kind {
                Blow::Fire | Blow::Thud => BOOM,
                Blow::Pulse => PULSE,
                _ => PUSH,
            }
        });
    }
    /// What Impulse does to the head of whoever casts it: radians upwards and metres
    /// back. Only the picture moves, the aim stays where it is.
    pub fn recoil(&self) -> (f32, f32) {
        let t = self.poise.cast - 0.08;
        if self.poise.power != 3 || self.remote.is_some() || !(0. ..1.).contains(&t) {
            return (0., 0.);
        }
        // A blow, a swing back beyond the middle, and rest.
        let blow = (t / 0.03).min(1.) * (-t * 8.).exp() * (t * 13.).cos() * (1. - t);
        let way = if self.poise.inward { -0.6 } else { 1. };
        (0.020 * blow * way, 0.05 * blow * way)
    }
    /// The ring that runs over the picture while the pressure of an explosion or a
    /// heavy fall passes the eye: how far it has come (0 the middle, 1 the corners)
    /// and how strong it is. Impulse is not pressure, it bends space: gravity.rs.
    pub fn ripple(&self) -> (f32, f32) {
        let eye = self.camera();
        let force = |w: &Wave| {
            let near = 1. - ((w.p - eye).len() / 14.).min(1.);
            let near = if w.kind == Blow::Thud { near * 0.5 } else { near };
            let t = w.age / RIPPLE;
            (t < 1. && w.d == O).then_some((t * 1.15, near * (1. - t)))
        };
        self.waves.iter().filter_map(force).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0., 0.))
    }
}

/// A light that is there for a moment. It lights whatever is drawn, but casts no
/// shadows. So that it does not shine through walls, it comes with the box of open
/// space around it.
#[derive(Clone, Copy)]
pub struct Glare {
    pub p: V,
    /// An electric arc shines along its whole length: the way from `p` to its other,
    /// weaker end. O for every other light.
    pub line: V,
    pub reach: f32,
    /// Linear, on the scale of the lamps.
    pub color: V,
    pub low: V,
    pub high: V,
}
impl Glare {
    pub const NONE: Glare = Glare { p: O, line: O, reach: 0., color: O, low: O, high: O };
}

/// From nothing up to 1 and back to nothing while `t` goes from 0 to 1, without a jump: the calm
/// shape of whatever would be a flash.
pub fn swell(t: f32) -> f32 {
    (t.clamp(0., 1.) * std::f32::consts::PI).sin().powi(2)
}

impl Game {
    /// The one flash that matters most to somebody at `eye`: explosions, burning
    /// fuel, the front of an Impulse, the player's launcher, or a bolt in the air.
    /// With `calm` (LIGHTNING / SOFT) nothing appears at once or stutters: it swells and goes.
    pub fn glare(&self, eye: V, calm: bool) -> Option<Glare> {
        const FIRE: V = V(17., 5.6, 1.3);
        const COLD: V = V(1.2, 13.5, 12.6);
        let mut all: Vec<(V, f32, V)> = Vec::new();
        for w in &self.waves {
            match w.kind {
                Blow::Fire if w.age < 0.55 => {
                    let bright = if calm { 1.1 * swell(w.age / 0.55) } else { 7. * (1. - w.age / 0.55).powi(2) };
                    all.push((w.p + Y * 0.5, 17., FIRE * bright));
                }
                Blow::Pulse if w.age < 0.5 => {
                    // It stutters, like anything electric that is dying.
                    let flicker = 0.55 + 0.45 * (w.age * 90.).sin();
                    let bright = if calm { 0.5 * swell(w.age / 0.5) } else { 2.6 * (1. - w.age / 0.5).powi(2) * flicker };
                    all.push((w.p, 12., V(3., 9., 17.) * bright));
                }
                Blow::Push | Blow::Pull if w.age < 0.36 => {
                    let t = w.age / 0.36;
                    let far = 1. + 6. * if w.kind == Blow::Pull { 1. - t } else { t };
                    let free = self.w.iter().map(|b| b.ray(w.p, w.d)).fold(far + 0.3, f32::min) - 0.3;
                    all.push((w.p + w.d * free, 9., COLD * (0.55 * (1. - t))));
                }
                _ => {}
            }
        }
        // Spilled fuel burns on for a while, and live water crackles.
        // Several fires close together make one big light, somewhere in the middle.
        let mut left: Vec<&blaze::Fire> = self.fires.iter().collect();
        while let Some(first) = left.first().copied() {
            let (near, rest): (Vec<_>, Vec<_>) = left.into_iter().partition(|f| (f.p - first.p).len() < 4.5);
            left = rest;
            let size = |f: &blaze::Fire| f.vigor() * (0.45 + (f.h.0 * f.h.2 * 4.).min(3.) * 0.25);
            let sum = near.iter().map(|f| size(f)).sum::<f32>().max(0.001);
            let mid = near.iter().fold(O, |a, f| a + (f.p + Y * (f.h.1 * 2. + 0.6)) * (size(f) / sum));
            let t = self.clock * 11. + first.p.0 * 7.;
            let dance = 0.8 + 0.2 * t.sin() * (t * 0.37).cos();
            all.push((mid, 8. + 4. * (sum / 3.).min(1.), FIRE * (0.8 * sum.min(3.2) * dance)));
        }
        // A burning bottle, in the hand or on its way.
        for b in self.held.iter().filter(|b| b.lit > 0.).map(|_| self.eye() + self.dir() * 0.7).chain(self.bits.iter().filter(|b| b.lit > 0.).map(|b| b.p)) {
            let t = self.clock * 13.;
            all.push((b, 6., FIRE * (0.30 * (0.8 + 0.2 * t.sin() * (t * 0.37).cos()))));
        }
        for ((low, high), left) in level().pools.iter().zip(&self.charged) {
            if *left > 0. {
                let mid = (*low + *high) * 0.5;
                let flicker = if calm { 0.6 } else { 0.6 + 0.4 * (self.clock * 71.).sin() * (self.clock * 23.).cos() };
                all.push((V(mid.0, high.1 + 0.4, mid.2), 8., V(3., 9., 17.) * (0.5 * flicker)));
            }
        }
        if self.poise.fired < 0.07 {
            let from = self.muzzle() + self.shot() * 0.3;
            let bright = if calm { 0.12 } else { 0.5 };
            all.push((from, 6., V(17., 9., 2.8) * (bright * (1. - self.poise.fired / 0.07))));
        }
        for b in self.bolts.iter().filter(|b| (b.p - eye).len() < 40.) {
            all.push((b.p, 5., if b.friendly { COLD } else { V(17., 1.9, 0.8) } * 0.32));
        }
        let strength = |(p, reach, c): &(V, f32, V)| {
            let d = (*p - eye).len();
            (c.0 + c.1 + c.2) * (reach / (1. + d)).min(1.)
        };
        // The arc in the player's own hand outshines everything of that size.
        let mut line = O;
        if self.arc.on > 0. {
            // Water throws all of it back at the eye, so there it is weaker.
            let (end, bright) = match self.arc.what {
                arc::Struck::Air => (O, 1.7),
                arc::Struck::Water => (Y * 0.5, 0.45),
                arc::Struck::Body => (self.arc.normal * 0.14, 2.1),
                _ => (self.arc.normal * 0.16, 1.5),
            };
            let arc = (self.arc.at + end, 11., V(5.8, 7.4, 17.) * (bright * self.arc.on * self.arc.on));
            if all.iter().all(|other| strength(other) < strength(&arc) * 3.) {
                line = self.muzzle() - arc.0;
                all = vec![arc];
            }
        }
        let (p, reach, color) = all.into_iter().max_by(|a, b| strength(a).total_cmp(&strength(b)))?;
        // How far it is to the walls, the floor and the ceiling. A few rays each way, so
        // that one pillar does not count as a wall.
        let near: Vec<&Block> = self.w.iter().filter(|b| b.kind != Kind::Glass && (b.p - p).len() - b.h.len() < reach).collect();
        let free = |p: V, d: V| {
            let (u, v) = (V(d.1, d.2, d.0) * 0.35, V(d.2, d.0, d.1) * 0.35);
            [O, u, v, u * -1., v * -1.]
                .iter()
                .map(|lean| {
                    let ray = (d + *lean).unit();
                    near.iter().map(|b| b.ray(p, ray)).fold(reach, f32::min) * ray.dot(d)
                })
                .fold(0., f32::max)
        };
        let room = |p: V| {
            let low = p - V(free(p, X * -1.), free(p, Y * -1.), free(p, Z * -1.));
            (low, p + V(free(p, X), free(p, Y), free(p, Z)))
        };
        let (mut low, mut high) = room(p);
        if line != O {
            // It can be long enough to reach from one room into the next.
            let (a, b) = room(p + line);
            low = V(low.0.min(a.0), low.1.min(a.1), low.2.min(a.2));
            high = V(high.0.max(b.0), high.1.max(b.1), high.2.max(b.2));
        }
        Some(Glare { p, line, reach, color, low, high })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wave_passes_and_is_forgotten() {
        let mut g = Game::new();
        g.menu = false;
        assert_eq!(g.ripple().1, 0.);
        let from = g.eye();
        g.blast(from, true);
        g.blast(from + X * 9., false);
        assert_eq!(g.waves.len(), 2);
        assert!(g.ripple().1 > 0.2, "an explosion nine metres away");
        g.waves.retain(|w| w.d != O);
        assert_eq!(g.ripple().1, 0., "Impulse bends space instead");
        g.blast(from + X * 9., false);
        g.spread(RIPPLE);
        assert_eq!(g.ripple().1, 0.);
        g.spread(PUSH);
        assert_eq!(g.waves.len(), 1, "smoke stays longer");
        g.spread(BOOM);
        assert!(g.waves.is_empty());
        for _ in 0..50 {
            g.shock(O, X, Blow::Push);
        }
        assert!(g.waves.len() < 13);
    }

    #[test]
    fn impulse_kicks_the_picture_but_not_the_aim() {
        let mut g = Game::new();
        g.menu = false;
        g.energy = 100.;
        let pitch = g.pitch;
        g.power(3);
        assert!(g.waves.len() == 1 && g.poise.power == 3 && !g.poise.inward);
        let mut most = 0f32;
        for _ in 0..150 {
            g.tick(1. / 120., &[0; 512]);
            most = most.max(g.recoil().0);
        }
        assert!(most > 0.012 && most < 0.03, "about a degree: {most}");
        assert!(g.recoil() == (0., 0.) && g.pitch == pitch);
    }

    #[test]
    fn with_soft_lightning_a_blast_and_a_pulse_swell_instead_of_flashing() {
        for kind in [Blow::Fire, Blow::Pulse] {
            let light = |calm: bool| -> Vec<f32> {
                let mut g = Game::new();
                let p = g.eye() + V(0., 0., -3.);
                g.waves.push(Wave { p, d: Y, age: 0., kind });
                (0..80).map(|i| {
                    g.waves[0].age = i as f32 / 120.;
                    g.glare(p, calm).map_or(0., |f| f.color.0 + f.color.1 + f.color.2)
                }).collect()
            };
            let top = |all: &[f32]| all.iter().fold(0f32, |a, b| a.max(*b));
            let (loud, soft) = (light(false), light(true));
            assert!(top(&soft) > 1. && top(&soft) < top(&loud) * 0.25, "{} of {}", top(&soft), top(&loud));
            // No step of a 120th of a second changes more than a twentieth of the whole.
            assert!(soft[0] == 0. && soft.windows(2).all(|w| (w[1] - w[0]).abs() < top(&soft) * 0.06));
            // Once it falls it does not rise again.
            let high = soft.iter().position(|x| *x == top(&soft)).unwrap();
            assert!(soft[high..].windows(2).all(|w| w[1] <= w[0]));
        }
    }
    #[test]
    fn a_flash_stays_in_its_room() {
        let mut g = Game::new();
        g.menu = false;
        assert!(g.glare(g.eye(), false).is_none());
        // In the lobby, under a ceiling four metres up.
        let p = V(-8., FLOOR[0] + 1., -48.);
        g.shock(p, O, Blow::Fire);
        let f = g.glare(p, false).unwrap();
        assert!(f.reach > 10. && f.color.0 > f.color.2 * 5., "an explosion is not blue");
        assert!(f.low.1 > FLOOR[0] - 0.6 && f.high.1 < FLOOR[1] + 0.2, "{:?} {:?}", f.low, f.high);
        // It is over soon.
        g.spread(0.6);
        assert!(g.glare(p, false).is_none());
    }
}

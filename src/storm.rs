//! The thunderstorm over the city.
//!
//! Lightning needs no memory: when and where each bolt comes down follows from
//! the mission clock alone, so nothing has to be saved and every part of the game
//! that asks gets the same answer. Thunder arrives later, as far behind the light
//! as the strike is away. While it rolls, guards hear less (`din`).
//!
//! The flash reaches the shaders through one of OpenGL's own light sources, which
//! nothing else uses. Every shader can read those without being handed anything,
//! see storm.glsl.
use super::*;

extern "C" {
    fn glLightfv(light: u32, name: u32, values: *const [f32; 4]);
}
const GL_LIGHT7: u32 = 0x4007;
const GL_AMBIENT: u32 = 0x1200;
const GL_DIFFUSE: u32 = 0x1201;
const GL_SPECULAR: u32 = 0x1202;

/// Average seconds between two strikes.
const EVERY: f32 = 41.;
/// How long thunder drowns out other noise, in seconds.
const ROLL: f32 = 3.2;

/// One bolt.
pub struct Strike {
    /// When, on the mission clock.
    pub at: f32,
    /// 1 right above the district, 0 behind the horizon.
    pub near: f32,
    /// Compass direction in radians.
    pub turn: f32,
    /// Picks the shape of the bolt.
    pub seed: f32,
}

/// A number from 0 to 1 that depends only on the strike and what it is for.
fn chance(strike: i32, what: u32) -> f32 {
    let mut z = (strike as u32).wrapping_mul(0x9e37_79b1) ^ what.wrapping_mul(0x85eb_ca6b);
    z = (z ^ (z >> 15)).wrapping_mul(0x2c1b_3c6d);
    z = (z ^ (z >> 12)).wrapping_mul(0x297a_2d39);
    (z ^ (z >> 15)) as f32 / u32::MAX as f32
}

impl Strike {
    /// Strike number `k` of the mission.
    pub fn number(k: i32) -> Self {
        Self {
            at: EVERY * k as f32 + 12. + 26. * chance(k, 1),
            near: 0.15 + 0.85 * chance(k, 2),
            turn: std::f32::consts::TAU * chance(k, 3),
            seed: chance(k, 4),
        }
    }
    /// The latest strike whose light is out already.
    pub fn latest(clock: f32) -> Option<Self> {
        let k = (clock / EVERY).floor() as i32;
        [k, k - 1].into_iter().filter(|k| *k >= 0).map(Self::number).find(|s| s.at <= clock)
    }
    /// When its thunder gets here.
    pub fn heard(&self) -> f32 {
        self.at + 0.7 + (1. - self.near) * 6.
    }
    /// Unit vector towards it.
    pub fn side(&self) -> V {
        V(self.turn.sin() * 0.92, 0.39, self.turn.cos() * 0.92)
    }
    /// Brightness of the sky around it, 0..1. A bolt is several strokes through
    /// the same channel, each gone in a blink. `soft` turns them into one slow
    /// swell for people who do not take flicker well.
    pub fn flash(&self, clock: f32, soft: bool) -> f32 {
        let t = clock - self.at;
        if !(0. ..2.).contains(&t) {
            return 0.;
        }
        let light = if soft {
            0.4 * (std::f32::consts::PI * t * 0.5).sin().powi(2)
        } else {
            [(0., 1.), (0.09, 0.5), (0.21, 0.85), (0.38, 0.4)]
                .iter()
                .filter(|(from, _)| t >= *from)
                .map(|(from, power)| power * (-(t - from) / 0.075).exp())
                .sum::<f32>()
                .min(1.)
        };
        light * (0.35 + 0.65 * self.near)
    }
}

/// Number of thunderclaps that have arrived so far, and how close the last was.
pub fn claps(clock: f32) -> (i32, f32) {
    let k = (clock / EVERY).floor() as i32;
    (k - 2..=k)
        .rev()
        .filter(|k| *k >= 0)
        .find(|k| Strike::number(*k).heard() <= clock)
        .map_or((0, 0.), |k| (k + 1, Strike::number(k).near))
}

/// How much of other noise the thunder drowns out right now, 0..1.
pub fn din(clock: f32) -> f32 {
    let (count, near) = claps(clock);
    if count == 0 {
        return 0.;
    }
    let t = clock - Strike::number(count - 1).heard();
    // Up at once, then rolling away.
    (1. - t / ROLL).clamp(0., 1.).sqrt() * (0.35 + 0.65 * near)
}

/// Hand the present flash to all shaders, and whether the player wants things calm.
pub(super) unsafe fn shine(clock: f32, soft: bool) {
    glLightfv(GL_LIGHT7, GL_AMBIENT, &[soft as u8 as f32, 0., 0., 0.]);
    let Some(s) = Strike::latest(clock) else {
        // Both, because OpenGL starts out with a bright bolt from nowhere.
        glLightfv(GL_LIGHT7, GL_DIFFUSE, &[0.; 4]);
        glLightfv(GL_LIGHT7, GL_SPECULAR, &[0., 1., 0., 0.]);
        return;
    };
    let light = s.flash(clock, soft);
    let side = s.side();
    // The channel itself glows a moment longer than the strokes. Not in soft mode.
    let bolt = if soft { 0. } else { light * (1. - (clock - s.at) / 0.7).clamp(0., 1.) };
    glLightfv(GL_LIGHT7, GL_DIFFUSE, &[0.56 * light, 0.70 * light, light, s.seed]);
    glLightfv(GL_LIGHT7, GL_SPECULAR, &[side.0, side.1, side.2, bolt]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thunder_follows_every_flash_and_drowns_out_noise() {
        let mut flashes = 0;
        for k in 0..60 {
            let s = Strike::number(k);
            let next = Strike::number(k + 1);
            assert!(s.heard() > s.at && next.at > s.heard() + 1., "strikes {k} and the next overlap");
            assert!(s.flash(s.at + 0.01, false) > 0.3 && s.flash(s.at - 0.01, false) == 0.);
            // Nothing jumps in the gentle version.
            assert!(s.flash(s.at + 0.01, true) < 0.01);
            assert_eq!(claps(s.heard() - 0.01).0, k);
            assert_eq!(claps(s.heard() + 0.01).0, k + 1);
            assert!(din(s.heard() + 0.1) > 0.3 && din(s.heard() + ROLL + 0.1) == 0.);
            flashes += 1;
        }
        assert_eq!(flashes, 60);
        assert!(claps(0.) == (0, 0.) && din(0.) == 0. && Strike::latest(0.).is_none());
    }
}

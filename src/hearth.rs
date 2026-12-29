//! Fires in old oil drums, and the people who live around them.
//!
//! A fire is a lamp that needs no electricity: Blackout and breakers do nothing to
//! it. It can be put out by hand or blown out with Impulse, which leaves a dark
//! corner. If somebody is still sitting there they will light it again, because it
//! is a cold night.
//!
//! `Game::embers` holds the state of every fire: 0 while it burns, otherwise the
//! seconds until somebody tries to light it.
use super::*;
use crate::clutter::Piece;
use level::{Form, Lamp, FLAME};

/// Where the drums stand: the middle of the foot.
pub const HEARTHS: [V; 3] = [
    // In front of the closed gate at the end of the market.
    V(25.4, 0., -67.2),
    // At the end of the west alley.
    V(-26.4, 0., -67.6),
    // In the dead station.
    V(-33.6, UNDER, -26.2),
];
/// Seconds until a fire that was put out is lit again.
const COLD: f32 = 40.;
/// Height of the coals, and of the middle of the flames.
pub const RIM: f32 = 0.80;
/// How close someone has to be to look after a fire.
const CIRCLE: f32 = 6.;

/// The roof of the camp in the market, for whoever wants to look down on it.
pub const ROOF: (V, V) = (V(26.7, 2.42, -71.85), V(30.3, 2.5, -68.5));

/// Add the light and the drum of every fire, and what is built around them.
pub fn kindle(l: &mut Level) {
    for p in HEARTHS {
        let below = p.1 < -1.;
        let room = V(9., if below { 4.6 } else { 6. }, 9.);
        l.lamps.push(Lamp {
            p: p + Y * (RIM + 0.32),
            color: 0xff8632,
            reach: 8.5,
            power: 0.85,
            circuit: if below { Circuit::Station } else { Circuit::Street },
            min: p - V(room.0, 0.3, room.2),
            max: p + room,
            form: Form::Bulb,
            flicker: FLAME,
        });
    }
    // Drawn below, in `dress`. The simulation only needs something to stand on.
    l.solid(Kind::City, ROOF.0, ROOF.1);
}

/// Number of the lamp that belongs to a fire.
fn lamp(i: usize) -> usize {
    static LAMPS: std::sync::OnceLock<Vec<usize>> = std::sync::OnceLock::new();
    LAMPS.get_or_init(|| {
        let at = |p: &V| level().lamps.iter().position(|l| l.flicker == FLAME && (l.p - *p).flat().len() < 0.1);
        HEARTHS.iter().map(|p| at(p).expect("every fire is a lamp")).collect()
    })[i]
}

impl Game {
    /// Is the fire with this lamp out? Nothing for lamps that are not fires.
    pub fn doused(&self, k: usize) -> bool {
        (0..HEARTHS.len()).any(|i| lamp(i) == k && self.embers[i] > 0.)
    }
    pub fn burning(&self, i: usize) -> bool {
        self.embers[i] <= 0.
    }
    /// Put a fire out.
    pub fn douse(&mut self, i: usize) {
        if self.burning(i) {
            self.embers[i] = COLD;
            self.sounds.push(Cue::Douse(HEARTHS[i] + Y * RIM));
            self.noise.push((HEARTHS[i], 5.));
        }
    }
    /// Somebody who sits around a cold drum lights it again. Without anybody, it
    /// stays dark.
    pub fn tend(&mut self, dt: f32) {
        for (i, p) in HEARTHS.iter().enumerate() {
            if self.embers[i] <= 0. {
                continue;
            }
            let warm = |g: &Guard| g.up() && !g.machine() && g.mind == Mind::Routine && (g.b.p - *p).len() < CIRCLE;
            if self.embers[i] > dt {
                self.embers[i] -= dt;
            } else if self.guards.iter().any(warm) {
                self.embers[i] = 0.;
                self.sounds.push(Cue::Kindle(*p + Y * RIM));
            }
        }
        // Too close is too close.
        for i in 0..HEARTHS.len() {
            let d = self.b.p - (HEARTHS[i] + Y * RIM);
            if self.burning(i) && d.flat().len() < 0.42 && (-0.4..0.6).contains(&d.1) {
                self.wounded(dt * 14., None);
            }
        }
    }
}

/// A drum with fire in it is not furniture to be moved, so it is not in a list of
/// clutter.rs but here.
pub fn furnish(l: &mut Level) {
    use Piece::*;
    for p in HEARTHS {
        clutter::put(l, p.1, &[(Stove, p.0, p.2, 20. + p.0 * 13.)]);
    }
    // --- The market camp: people who missed the last train by about nine years ---
    clutter::put(l, 0., &[
        (Daybed, 28.6, -71.3, 0.), (RugRed, 28.3, -69.9, 4.),
        (Crate, 26.95, -71.2, 88.), (Crate, 26.95, -71.2, 94.), (Boombox, 26.95, -71.15, 28.),
        (Monobloc, 24.2, -68.3, 48.), (Monobloc, 26.9, -66.9, -100.), (Tub, 24.0, -66.0, 130.),
        (Food, 29.9, -69.2, -80.), (Books, 29.95, -70.0, -95.), (Kettle, 27.3, -70.3, 20.), (Blanket, 28.7, -71.25, 90.),
        (Bag, 30.1, -67.2, 15.), (Bag, 30.0, -66.5, 110.), (Can, 30.0, -65.6, W), (Suitcase, 25.95, -71.4, 8.),
        (Tyre, 27.2, -59.9, 80.), (Tyre, 27.2, -59.9, 95.), (Jerrycan, 27.1, -61.0, 100.), (Toolbox, 27.0, -62.7, 70.),
        (Barrier, 24.6, -57.6, 8.), (Barrier, 22.4, -57.9, -12.), (Payphone, 19.0, -62.6, E), (Bag, 19.4, -66.4, 40.),
        (Can, 19.4, -67.4, E), (Carton, 19.6, -68.4, 60.), (Handtruck, 19.7, -69.6, 70.),
    ]);
    // --- The end of the alley: one man, his things, and a view ---
    clutter::put(l, 0., &[
        (Chest, -28.9, -70.6, 86.), (Lounge, -28.4, -68.6, 82.), (Crate, -28.9, -66.9, 80.), (Television, -28.9, -66.9, 74.),
        (Ladder, -28.7, -64.9, 60.), (Handtruck, -24.6, -71.2, 170.), (Bag, -25.6, -71.2, 30.), (Bag, -26.3, -71.35, 140.),
        (Cement, -23.4, -71.2, 88.), (Cement, -23.4, -71.2, 95.), (Tyre, -19.2, -70.2, 100.), (Tyre, -19.2, -70.2, 60.),
        (Tyre, -19.3, -69.4, 80.), (Tub, -19.4, -67.6, 100.), (Toolcart, -20.2, -71.2, 178.), (Manhole, -23.2, -63.2, 0.),
        (Compressor, -21.65, -71.1, 91.),
    ]);
    // --- The station ---
    clutter::put(l, UNDER, &[
        (Monobloc, -34.7, -27.2, 50.), (Crate, -32.4, -27.4, 40.), (Bag, -34.9, -28.6, 80.), (Food, -36.9, -27.3, 80.),
    ]);
}
const E: f32 = 90.;
const W: f32 = -90.;

#[cfg(test)]
mod tests {
    use crate::world::Use;
    use super::*;
    const DT: f32 = 1. / 120.;

    #[test]
    fn a_fire_needs_no_power_and_can_be_put_out() {
        let mut g = Game::new();
        g.menu = false;
        let at = HEARTHS[0] + V(-1.6, 1.2, 0.);
        let w = g.w.clone();
        let bright = g.lamplight(at, &w);
        g.power[Circuit::Street as usize] = false;
        let fire = g.lamplight(at, &w);
        assert!(fire > 0.4, "{fire} without power, {bright} with");
        g.douse(0);
        let dark = g.lamplight(at, &w);
        assert!(dark < fire * 0.6, "{dark} after {fire}");
        // The people around it light it again.
        for _ in 0..((COLD + 1.) / DT) as usize {
            g.tend(DT);
        }
        assert!(g.burning(0));
        // Nobody does if they are gone.
        g.douse(0);
        for who in &mut g.guards {
            who.hp = 0;
        }
        for _ in 0..((COLD + 1.) / DT) as usize {
            g.tend(DT);
        }
        assert!(!g.burning(0));
    }

    #[test]
    fn it_is_offered_and_impulse_blows_it_out() {
        let mut g = Game::new();
        g.menu = false;
        for (i, p) in HEARTHS.iter().enumerate() {
            g.b.p = *p + V(1.1, 0., 0.3);
            let to = (*p + Y * RIM - g.eye()).unit();
            g.yaw = to.0.atan2(-to.2);
            g.pitch = to.1.asin();
            assert!(matches!(g.target_use(), Some(Use::Douse(k)) if k == i), "nothing offered at fire {i}");
        }
        g.b.p = HEARTHS[1] + V(3., 0., 0.);
        g.yaw = -std::f32::consts::FRAC_PI_2;
        g.pitch = -0.1;
        let from = g.eye();
        g.blast(from, true);
        assert!(!g.burning(1));
    }
}

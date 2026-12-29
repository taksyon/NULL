//! What the player's head does by itself: it follows a swing of the blade, jerks back
//! from a shot, bobs along on a ladder.
//!
//! Only the picture moves. The aim stays exactly where the mouse put it, so nothing in
//! here can make a shot miss. Every movement has to start and end at nothing, stay
//! small (a few degrees), and be over quickly: a head that never rests makes people
//! seasick.
//!
//! Each action has its own function below. [`Game::nod`] adds them up, render.rs moves
//! the camera by the sum.
use super::*;

/// How far the head is from where the mouse holds it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Nod {
    /// Radians: looking higher, looking further right, head tilted to the right.
    pub up: f32,
    pub turn: f32,
    pub roll: f32,
    /// Metres: to the right, up, and forward, as the eyes see it.
    pub shift: V,
}
impl Nod {
    pub const NONE: Nod = Nod { up: 0., turn: 0., roll: 0., shift: O };
}
impl std::ops::Add for Nod {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Nod { up: self.up + b.up, turn: self.turn + b.turn, roll: self.roll + b.roll, shift: self.shift + b.shift }
    }
}

/// Seconds until the kick of a shot is forgotten.
const KICK: f32 = 0.45;

impl Game {
    /// Everything that moves the head right now. Nothing in third person, in a stolen
    /// camera or behind a menu.
    pub fn nod(&self) -> Nod {
        if self.third || self.remote.is_some() || self.menu {
            return Nod::NONE;
        }
        let (up, back) = self.recoil();
        Nod { up, shift: Z * -back, ..Nod::NONE }
            + self.nod_swing()
            + self.nod_shot()
            + self.nod_climb()
            + self.nod_drop()
            + self.nod_throw()
    }
    /// Where the picture is taken from and which way it looks: place, yaw, pitch, roll.
    /// The drawing and the marks on the display both start from here.
    pub fn sight(&self) -> (V, f32, f32, f32) {
        let n = self.nod();
        let (d, r) = (self.dir(), self.right());
        let up = V(r.1 * d.2 - r.2 * d.1, r.2 * d.0 - r.0 * d.2, r.0 * d.1 - r.1 * d.0);
        let e = self.camera() + r * n.shift.0 + up * n.shift.1 + d * n.shift.2;
        (e, self.yaw + n.turn, self.pitch + n.up, n.roll)
    }
    /// The blade: the head goes along with the cut.
    fn nod_swing(&self) -> Nod {
        Nod::NONE
    }
    /// The launcher, the ARC and the powers of the left hand. Impulse has its own kick,
    /// see `recoil` in shock.rs.
    ///
    /// A shot is a short sharp kick, up and to the right, away from the launcher. A power
    /// is a soft push that goes the way of the hand. While the ARC burns, everything
    /// trembles a little.
    fn nod_shot(&self) -> Nod {
        let p = &self.poise;
        let mut n = Nod::NONE;
        // Up within two pictures, a little too far back, and still after a third of a second.
        let t = p.shot;
        if t < KICK {
            let k = (t / 0.028).min(1.) * (-t * 11.).exp() * (t * 15.).cos() * (1. - t / KICK);
            n = n + Nod { up: 0.021 * k, turn: 0.007 * k, roll: 0.013 * k, shift: V(0.004, 0.002, -0.016) * k };
        }
        // Where the hand pulls the head: up, turn and roll, in thousandths of a radian. It
        // begins with the grip of the hand, not with the key.
        let (from, long, way) = match p.power {
            1 => (0.15, 0.55, V(-3., -4., -14.)),
            2 => (0.22, 0.50, V(5., -7., 4.)),
            4 => (0.10, 0.75, V(-2., 9., 6.)),
            _ => (0., 0., O),
        };
        let t = p.cast - from;
        if (0. ..long).contains(&t) {
            let k = (std::f32::consts::PI * (t / long).sqrt()).sin().powi(2) * 0.001;
            n = n + Nod { up: way.0 * k, turn: way.1 * k, roll: way.2 * k, shift: Z * (way.2.abs() * 0.4 * k) };
        }
        if self.arc.on > 0. {
            // Slow enough to look like a tremble at any frame rate, too small to blur.
            let (t, w) = (self.clock * std::f32::consts::TAU, self.arc.on * 0.0011);
            let shake = |a: f32, b: f32| ((t * a).sin() + (t * b).sin() * 0.6) * w;
            n = n + Nod { up: shake(11.3, 17.9) + 0.7 * w, turn: shake(9.7, 19.1), roll: shake(7.9, 14.3) * 0.8, shift: Z * (-6. * w) };
        }
        n
    }
    /// Ladders, pipes and ledges.
    fn nod_climb(&self) -> Nod {
        Nod::NONE
    }
    /// Falling with the blade raised, and landing on somebody.
    fn nod_drop(&self) -> Nod {
        let soft = |t: f32| {
            let t = t.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        // The eyes go down to where the boots will land, the raised arm pulls the head
        // a little to its side.
        let dive = soft(self.poise.dive);
        // An empty landing: the head goes down with the blade and follows it to the left.
        let t = self.plunge.landed;
        let blow = soft(t / 0.07) * (1. - soft((t - 0.08) / 0.34));
        let after = soft((t - 0.02) / 0.14) * (1. - soft((t - 0.18) / 0.36));
        Nod {
            up: -0.075 * dive - 0.055 * blow,
            turn: 0.012 * dive - 0.035 * after,
            roll: 0.018 * dive - 0.030 * after,
            shift: Y * (-0.05 * blow),
        }
    }
    /// Heaving a body off the shoulder.
    fn nod_throw(&self) -> Nod {
        let (back, ahead) = self.poise.throw();
        Nod {
            up: 0.018 * back - 0.062 * ahead,
            turn: -0.030 * back + 0.026 * ahead,
            roll: -0.034 * back + 0.026 * ahead,
            shift: V(-0.020, -0.022, -0.045) * back + V(0.012, -0.032, 0.075) * ahead,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever the hands do, the head comes back to rest and never swings far.
    #[test]
    fn the_head_stays_calm_and_comes_back() {
        const DT: f32 = 1. / 120.;
        // Blade, launcher, all five powers.
        for key in [9, 1000, 30, 31, 32, 33, 34] {
            let mut g = Game::new();
            g.menu = false;
            g.guards.truncate(1);
            g.energy = 100.;
            match key {
                9 => g.attack(true),
                1000 => g.attack(false),
                k => g.key(k),
            }
            let mut last = g.nod();
            for _ in 0..240 {
                g.tick(DT, &[0; 512]);
                let n = g.nod();
                assert!(n.up.abs() < 0.12 && n.turn.abs() < 0.12 && n.roll.abs() < 0.12 && n.shift.len() < 0.16, "{key}: {n:?}");
                // No jumps from one step to the next.
                assert!((n.up - last.up).abs() < 0.02 && (n.turn - last.turn).abs() < 0.02 && (n.roll - last.roll).abs() < 0.02, "{key}: {last:?} {n:?}");
                last = n;
            }
            assert!(last.up.abs() + last.turn.abs() + last.roll.abs() + last.shift.len() < 0.002, "{key}: {last:?}");
        }
    }
}

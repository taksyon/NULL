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
    fn nod_shot(&self) -> Nod {
        Nod::NONE
    }
    /// Ladders, pipes and ledges.
    fn nod_climb(&self) -> Nod {
        Nod::NONE
    }
    /// Falling with the blade raised, and landing on somebody.
    fn nod_drop(&self) -> Nod {
        Nod::NONE
    }
    /// Heaving a body off the shoulder.
    fn nod_throw(&self) -> Nod {
        Nod::NONE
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

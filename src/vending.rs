//! Vending machines: SLAKE and MNEMO, the two drinks everybody in the city can afford.
//!
//! For a few credits a can falls into the tray. SLAKE refills some flux, MNEMO
//! closes a wound or two, and the empty can is as good a thing to throw as any other
//! (toss.rs). Whoever has no money, or finds the power out, can kick the machine:
//! the third kick shakes a can loose, but every one of them is heard. Impulse and
//! explosions knock out several at once, with all the noise that makes.
//!
//! The machines stand where backrooms.rs puts them.
use super::*;
use backrooms::{Unit, What, UNITS};
use toss::{Bit, Junk};

/// Credits for one can.
pub const PRICE: i32 = 10;
/// Seconds from the button to the can.
const WAIT: f32 = 1.7;
/// Cans in a full machine, and kicks until one falls out.
const FULL: u8 = 6;
const KICKS: u8 = 3;
/// How far a kick is heard, and the can that falls by itself.
const KICK_NOISE: f32 = 9.;
const FALL_NOISE: f32 = 4.;
/// Metres one may walk away while waiting for the drink.
const CLOSE: f32 = 2.6;

data! {
    /// What one machine is up to.
    #[derive(Copy, Debug, PartialEq)]
    struct Automat {
        left: u8,
        dents: u8,
        /// Seconds until the can falls, 0 while nobody has asked for one.
        due: f32,
    }
}
impl Automat {
    pub const NEW: Automat = Automat { left: FULL, dents: 0, due: 0. };
}

/// All of them, in the order of `Game::automats`.
pub fn machines() -> impl Iterator<Item = &'static Unit> {
    UNITS.iter().filter(|u| u.what == What::Vending)
}
/// Which of the two drinks it sells: 0 is SLAKE, 1 is MNEMO.
pub fn brand(unit: &Unit) -> usize {
    (chance((unit.seed() as u32).wrapping_add(21)) > 0.5) as usize
}
/// The names on the front.
pub const BRANDS: [&str; 2] = ["SLAKE", "MNEMO"];

/// Point in front of the buttons, and the tray the cans fall into.
pub fn front(unit: &Unit) -> V {
    unit.at(0.12, 1.15, 0.42)
}
fn tray(unit: &Unit) -> V {
    unit.at(-0.1, 0.24, 0.52)
}

impl Game {
    /// Electricity for one of them.
    fn chilled(&self, n: usize) -> bool {
        // The light of the machine knows which circuit it hangs on.
        let p = machines().nth(n).unwrap().at;
        level().lamps.iter().find(|l| l.form == level::Form::Glow && (l.p - p).flat().len() < 0.9).is_some_and(|l| self.live(l.circuit))
    }
    /// Is there anything in it?
    pub fn stocked(&self, n: usize) -> bool {
        self.automats[n].left > 0 && self.automats[n].due <= 0.
    }
    /// Can and will the player pay?
    pub fn thirsty(&self, n: usize) -> bool {
        self.credits >= PRICE && self.chilled(n)
    }
    /// The use key in front of a machine.
    pub fn vend(&mut self, n: usize) {
        let unit = machines().nth(n).unwrap();
        let at = front(unit);
        if self.thirsty(n) {
            self.credits -= PRICE;
            self.automats[n].due = WAIT;
            self.sounds.push(Cue::Vend(at));
            return;
        }
        self.sounds.push(Cue::Dent(at));
        self.noise.push((at, KICK_NOISE));
        self.automats[n].dents += 1;
        if self.automats[n].dents >= KICKS {
            self.automats[n].dents = 0;
            self.serve(n);
        }
    }
    /// Something struck the scenery at `p`: everything that is loose falls out.
    pub fn rattle(&mut self, p: V, reach: f32) {
        for (n, unit) in machines().enumerate() {
            if (unit.at + Y * 0.95 - p).len() > reach + 0.7 || self.automats[n].left == 0 || reach < 0.5 {
                continue;
            }
            let some = self.automats[n].left.min(3);
            self.automats[n].left -= some;
            for k in 0..some as u32 {
                let r = |i: u32| chance(self.beat + k * 7 + i) - 0.5;
                let v = unit.axes().1 * (2.2 + r(0)) + unit.axes().0 * (r(1) * 2.) + Y * 0.6;
                self.bits.push(can(unit, tray(unit) + unit.axes().0 * (k as f32 * 0.09 - 0.09), v, self.beat + k));
            }
            self.sounds.push(Cue::Dent(front(unit)));
            self.noise.push((front(unit), KICK_NOISE + 2.));
        }
    }
    /// Let the cans fall that have been paid for.
    pub fn dispense(&mut self, dt: f32) {
        for n in 0..self.automats.len() {
            let before = self.automats[n].due;
            if before > 0. {
                self.automats[n].due = (before - dt).max(0.);
                if self.automats[n].due <= 0. {
                    self.serve(n);
                }
            }
        }
    }
    /// One can. Whoever stands there drinks it and drops the rest.
    fn serve(&mut self, n: usize) {
        let unit = machines().nth(n).unwrap();
        self.automats[n].left = self.automats[n].left.saturating_sub(1);
        self.noise.push((tray(unit), FALL_NOISE));
        self.bits.push(can(unit, tray(unit), unit.axes().1 * 0.9 + unit.axes().0 * 0.2, self.beat));
        if (front(unit) - self.b.p).flat().len() > CLOSE {
            return;
        }
        if brand(unit) == 0 {
            self.energy = (self.energy + 35.).min(100.);
            self.say("SLAKE   /   +35 FLUX");
        } else {
            self.hp = (self.hp + 25.).min(self.vitality());
            self.say("MNEMO   /   +25 HEALTH, AND SOMEBODY'S SUMMER");
        }
    }
}
/// A can on its way out of the tray.
fn can(unit: &Unit, p: V, v: V, seed: u32) -> Bit {
    let up = unit.axes().0;
    let spin = unit.axes().1 * (6. * chance(seed));
    Bit { kind: Junk::Can, label: brand(unit) as u8 * 2, p, v, up, spin, still: false, from: None, lit: 0. }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::run;
    use crate::world::Use;

    /// A game in front of machine `n`, looking at it, with nobody else about.
    fn at(n: usize) -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.no_radio();
        for who in &mut g.guards {
            who.hp = 0;
        }
        let unit = machines().nth(n).unwrap();
        g.b.p = unit.at + unit.axes().1 * 1.1 + Y * 0.02;
        let d = (front(unit) - g.eye()).unit();
        g.yaw = d.0.atan2(-d.2);
        g.pitch = d.1.asin();
        g.loot.clear();
        g
    }

    #[test]
    fn a_drink_costs_money_and_leaves_a_can() {
        for (n, unit) in machines().enumerate() {
            let mut g = at(n);
            assert_eq!(g.target_use(), Some(Use::Vend(n)), "machine {n} at {:?}", unit.at);
            (g.credits, g.energy, g.hp) = (25, 20., 40.);
            let cans = g.bits.len();
            g.interact();
            assert_eq!((g.credits, g.automats[n].left), (15, FULL));
            run(&mut g, WAIT + 0.1);
            assert_eq!((g.automats[n].left, g.bits.len()), (FULL - 1, cans + 1));
            assert!(g.energy > 50. || g.hp > 60., "nothing happened: {} {}", g.energy, g.hp);
            run(&mut g, 3.);
            let can = g.bits.last().unwrap();
            assert!((can.p - unit.at).len() < 4. && (can.p.1 - unit.at.1).abs() < 0.2, "the can went to {:?}", can.p);
        }
    }

    #[test]
    fn without_money_it_takes_three_loud_kicks() {
        let mut g = at(0);
        g.energy = 20.;
        for k in 0..KICKS {
            assert_eq!(g.automats[0], Automat { left: FULL, dents: k, due: 0. });
            g.noise.clear();
            g.interact();
            assert!(g.noise.iter().any(|(_, far)| *far >= KICK_NOISE));
        }
        assert_eq!(g.automats[0].left, FULL - 1);
        // An explosion does not wait for the third kick.
        let cans = g.bits.len();
        g.rattle(machines().next().unwrap().at + Y, 3.);
        assert_eq!((g.automats[0].left, g.bits.len()), (FULL - 4, cans + 3));
        // Without electricity nobody can pay.
        g.credits = 100;
        assert!(g.thirsty(0));
        g.generator = false;
        assert!(!g.thirsty(0));
    }
}

//! What the right hand has in it, as the player sees it.
//!
//! For the rules a bottle is in the hand the moment the key is pressed, and can be thrown
//! right away (toss.rs). A hand is slower than that: it drops out of the picture with
//! whatever it has, takes the other thing down there, where nobody sees it, and comes up
//! again. This file only counts how far it has got. Like the rest of [`Poise`] it never
//! feeds back into the rules. What it looks like is in arm_right.rs and hero.rs.
use super::*;
use toss::Bit;

data! {
    #[derive(Copy, Debug)]
    struct RightHand {
        /// The bottle or can to be seen in it. [`Game::held`] is ahead of this.
        thing: Option<Bit>,
        /// The blade is in it. Without either of them the hand is empty: it has just thrown.
        blade: bool,
        /// How far it is on its way out of the picture, 0..1. Things only change at 1.
        down: f32,
        /// How far the blade is folded, 0..1. It slides together on its way out, and out of
        /// the handle when it comes back.
        fold: f32,
    }
}
impl Default for RightHand {
    fn default() -> Self {
        Self { thing: None, blade: true, down: 0., fold: 0. }
    }
}

/// Seconds until the hand is out of the picture, and until it is back in its place. The
/// last one is for a hand that has something urgent to do.
const DOWN: f32 = 0.17;
const UP: f32 = 0.20;
const HURRY: f32 = 0.12;
/// Seconds the blade needs to fold.
const FOLD: f32 = 0.10;
/// Seconds of a cut or a throw that nobody wants to miss. After a throw the arm has followed
/// through by then, and the hand goes for the blade.
const STRIKE: f32 = 0.15;

impl RightHand {
    /// Whether it is this one. Where it lies, or lay before, tells it from all the others.
    fn has(&self, b: &Bit) -> bool {
        self.thing.is_some_and(|t| t.p == b.p)
    }
    /// How far it has dropped, 0..1. It falls, and arrives softly on the way back.
    pub fn low(&self) -> f32 {
        self.down * self.down
    }
    /// The rules have put `b` down at `to`.
    pub fn sets_down(&mut self, b: &Bit, to: V) {
        if self.has(b) {
            self.thing = Some(Bit { p: to, ..*b });
        }
    }
    /// The rules have thrown it. That is the one thing that leaves the hand in plain sight.
    pub fn lets_fly(&mut self, b: &Bit) {
        if self.has(b) {
            self.thing = None;
        }
    }
    /// Nothing in it, as after a throw.
    pub fn empty(&self) -> bool {
        !self.blade && self.thing.is_none()
    }
}

impl Game {
    /// One step of the right hand towards what the rules want it to have.
    pub fn change_hands(&mut self, dt: f32) {
        let urgent = self.plunge.armed.is_some() || self.poise.swing < STRIKE;
        let (thing, blade) = (self.held, self.held.is_none() && self.poise.tossed > STRIKE);
        let h = &mut self.poise.hand;
        let done = h.blade == blade && h.thing.map(|t| t.p) == thing.map(|t| t.p);
        let [down, up] = if urgent { [HURRY; 2] } else { [DOWN, UP] };
        h.down = (h.down + if done { -dt / up } else { dt / down }).clamp(0., 1.);
        h.fold = (h.fold + if h.blade && blade { -dt / up } else { dt / FOLD }).clamp(0., 1.);
        if done || h.down >= 1. {
            (h.thing, h.blade) = (thing, blade);
        }
    }
    /// Is the blade to be seen in the right hand?
    pub fn wields(&self) -> bool {
        self.poise.hand.blade && self.unburdened()
    }
    /// Not while the hand is busy with somebody.
    pub fn unburdened(&self) -> bool {
        self.carry.is_none() && self.grab.is_none() && self.poise.hurled > 0.6 && self.blade_out()
    }
    /// The bottle or can to be seen in the right hand. From outside it is there at once.
    pub fn grasped(&self) -> Option<&Bit> {
        if self.third { self.held.as_ref() } else { self.poise.hand.thing.as_ref() }
    }
    /// All the others, where they are to be seen. What the hand has not reached yet still
    /// lies there, and what it has not let go of yet does not.
    pub fn strewn(&self) -> impl Iterator<Item = &Bit> {
        let hand = self.grasped().map(|b| b.p);
        let leaves = hand.filter(|p| self.held.is_none_or(|b| b.p != *p));
        let waits = self.held.iter().filter(move |b| Some(b.p) != hand);
        self.bits.iter().filter(move |b| Some(b.p) != leaves).chain(waits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use toss::Junk;
    const DT: f32 = 1. / 120.;

    fn run(g: &mut Game, seconds: f32) {
        for _ in 0..(seconds / DT).round() as usize {
            g.tick(DT, &[0; 512]);
            // Wherever it is on its way, everything is to be seen in exactly one place.
            let seen: Vec<V> = g.strewn().chain(g.grasped()).map(|b| b.p).collect();
            assert_eq!(seen.len(), g.bits.len() + g.held.is_some() as usize, "{:?}", g.poise.hand);
        }
    }
    fn take(g: &mut Game, kind: Junk) {
        let i = g.bits.iter().position(|b| b.kind == kind).unwrap();
        g.grasp(i);
    }

    #[test]
    fn the_hand_changes_things_at_the_bottom_and_never_keeps_the_rules_waiting() {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        run(&mut g, 0.1);
        // The bottle is taken at once, but the hand still has to put the blade away.
        take(&mut g, Junk::Bottle);
        run(&mut g, 0.1);
        assert!(g.held.is_some() && g.wields() && g.grasped().is_none());
        g.third = true;
        assert!(g.grasped().is_some(), "seen from outside it is there");
        g.third = false;
        run(&mut g, 0.1);
        assert!(!g.wields() && g.grasped().is_some() && g.poise.hand.down > 0.5);
        run(&mut g, 0.2);
        assert_eq!(g.poise.hand.down, 0.);
        // One for another.
        take(&mut g, Junk::Can);
        run(&mut g, 0.1);
        assert!(g.held.unwrap().kind == Junk::Can && g.grasped().unwrap().kind == Junk::Bottle);
        run(&mut g, 0.3);
        assert!(g.grasped().unwrap().kind == Junk::Can && g.poise.hand.down == 0.);
        // A throw leaves the hand in plain sight. It goes for the blade before the next cut is allowed.
        g.attack(true);
        assert!(g.held.is_none() && g.grasped().is_none() && g.poise.hand.empty());
        run(&mut g, 0.1);
        assert!(g.poise.hand.empty() && g.poise.hand.down == 0.);
        while g.cool > 0. {
            run(&mut g, DT);
        }
        assert!(g.wields());
        run(&mut g, 0.3);
        // Taken and thrown in the same moment: the hand has nothing to do with it.
        take(&mut g, Junk::Bottle);
        g.attack(false);
        assert!(g.held.is_none() && g.bits.iter().any(|b| b.from.is_some()));
        run(&mut g, 0.6);
        // Changed one's mind on the way: the blade never leaves.
        take(&mut g, Junk::Can);
        run(&mut g, 0.1);
        g.put_down();
        for _ in 0..30 {
            assert!(g.wields());
            run(&mut g, DT);
        }
        assert!(g.poise.hand.down == 0. && g.poise.hand.fold == 0.);
    }
}

//! Riding down a cable: two steel ropes that somebody strung up to move loads.
//!
//! Jump against one from below and the player hooks on and rides to the lower end,
//! faster and faster, with sparks and a noise that people hear. Jump or crouch lets go
//! at any point and keeps the speed. Riding is part of climbing (pipes.rs): the same
//! hands, the same pause before taking hold again.
use super::*;

/// Upper and lower end of each rope.
pub const LINES: [(V, V); 2] = [
    // From the gap in the parapet of Lethe House down to the market.
    (V(43.6, 23.1, -21.8), V(24.6, 4.4, -21.8)),
    // From the roof of the tower back to the tallest cooling stack.
    (V(9., 28.7, -34.9), V(10., 22.7, -15.4)),
];
/// Feet below the rope.
const HANG: f32 = 2.05;
/// How near the hands have to be.
const CATCH: f32 = 0.55;
const FASTEST: f32 = 13.;

impl Game {
    /// Where the feet are, some metres down a rope.
    fn below_line(id: usize, along: f32) -> V {
        let (a, b) = LINES[id];
        a + (b - a).unit() * along - Y * HANG
    }
    /// Direction the rope leads in, while hanging on one.
    pub fn line_way(&self) -> Option<V> {
        self.climber.line.map(|(id, _)| (LINES[id].1 - LINES[id].0).unit())
    }

    /// Standing where a jump would reach the upper part of a rope? For the prompt.
    pub fn under_line(&self) -> bool {
        self.b.ground
            && LINES.iter().enumerate().any(|(id, (a, b))| {
                let along = (self.b.p + Y * HANG - *a).dot((*b - *a).unit());
                let d = Self::below_line(id, along) - self.b.p;
                (-0.6..4.).contains(&along) && d.flat().len() < 0.8 && (0. ..1.7).contains(&d.1)
            })
    }

    /// Ride for one step, or hook on. Returns false when not on a rope.
    pub fn ride_line(&mut self, dt: f32, busy: bool, jump: bool, (low, drop): (bool, bool), w: &[Block]) -> bool {
        if self.climber.line.is_none() {
            if busy || low || self.b.ground || self.climber.on.is_some() || self.climber.pause > 0. {
                return false;
            }
            let found = (0..LINES.len()).find_map(|id| {
                let (a, b) = LINES[id];
                let along = (self.b.p + Y * HANG - a).dot((b - a).unit());
                let near = (Self::below_line(id, along) - self.b.p).len() < CATCH;
                (near && along > -0.3 && along < (b - a).len() - 2.).then_some((id, along.max(0.)))
            });
            let Some((id, along)) = found else { return false };
            self.climber.line = Some((id, along));
            let way = (LINES[id].1 - LINES[id].0).unit();
            self.climber.pace = self.b.v.dot(way).max(1.5);
            self.climber.rung = 0.;
            self.jump_buffer = 0.;
            self.slide = 0.;
            self.sounds.push(Cue::Reel);
        }
        let Some((id, along)) = self.climber.line else { return false };
        let (a, b) = LINES[id];
        let way = (b - a).unit();
        let pace = (self.climber.pace + 9. * -way.1 * dt * 1.6).min(FASTEST);
        let next = along + pace * dt;
        let done = next >= (b - a).len() - 0.6;
        // Let go by choice, at the end, or when something is in the way.
        let leaps = jump && self.jump_buffer > 0.;
        let d = Self::below_line(id, next) - self.b.p;
        let ease = (dt * 18.).min(1.);
        self.b.v = way * pace + (d - way * d.dot(way)) * (ease / dt);
        let size = self.stance();
        let hit = !busy && !drop && !leaps && !done && sweep(&mut self.b, size, w, dt).is_some();
        if busy || drop || leaps || done || hit {
            self.climber.line = None;
            self.climber.pause = 0.35;
            self.jump_buffer = 0.;
            self.b.v = if hit { O } else { way * (pace * if done { 0.45 } else { 0.8 }) };
            if leaps {
                self.b.v.1 += 5.5;
            }
            return false;
        }
        self.b.ground = false;
        self.climber.line = Some((id, next));
        self.climber.pace = pace;
        self.climber.rung += pace * dt;
        if self.climber.rung > 0.35 {
            self.climber.rung = 0.;
            let at = self.b.p + Y * HANG;
            for k in 0..3u32 {
                let r = |j: u32| chance(self.beat + k * 7 + j) - 0.5;
                self.fx.push((at, way * -2. + V(r(0) * 3., r(1) * 2., r(2) * 3.), 0.25, 0xffb45a));
            }
            self.noise.push((at, 7.));
        }
        if self.beat.is_multiple_of(70) {
            self.sounds.push(Cue::Reel);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ropes_carry_the_player_down_unharmed() {
        for (id, (a, b)) in LINES.into_iter().enumerate() {
            let mut g = Game::new();
            g.menu = false;
            g.guards.truncate(1);
            g.cams.clear();
            // Onto the roof below the upper end, and a jump straight up.
            g.b = body(Game::below_line(id, 0.) - Y * 1.);
            for _ in 0..60 {
                g.tick(1. / 120., &[0; 512]);
            }
            assert!(g.under_line(), "{id}: no prompt");
            assert!(g.b.ground && a.1 - g.b.p.1 < 4., "{id}: no floor below the end, {:?}", g.b.p);
            g.key(44);
            let mut fastest = 0f32;
            for _ in 0..600 {
                g.tick(1. / 120., &[0; 512]);
                fastest = fastest.max(g.b.v.len());
            }
            let miss = (g.b.p - b).flat().len();
            assert!(miss < 5. && g.b.ground && g.hp == 100., "{id}: {:?} with {} left", g.b.p, g.hp);
            assert!(fastest > 7., "{id}: {fastest}");
        }
    }
}

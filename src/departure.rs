//! The last second of the mission: USE on the pad, a step towards the car that hovers there, and the picture goes dark before the page with the results.
//!
//! The mission is won the moment USE is pressed, so nothing can go wrong any more. What follows is
//! only shown: `leaving` counts down in steps of the game, is saved like everything else, and at 0
//! the page appears. A game that is won without it (tests, old saves) is at the page at once.
use super::*;

/// Seconds from USE to the page.
pub const LONG: f32 = 1.5;
/// Where the car for the way out hovers: its wheels a step above the pad, a stride from its south edge,
/// where nobody can walk into it. garage.rs draws the car, traffic.rs its lamps and what holds it up.
pub const HOVER: V = V(10., 16.35, -5.9);
/// The way its bonnet points, in radians: west, its side to the pad, so that its headlamps dazzle nobody
/// who comes along the roofs from the east.
pub const BONNET: f32 = -std::f32::consts::FRAC_PI_2;
/// How much of the way to the car's door the eyes go. The rest is left to the dark.
const STRIDE: f32 = 0.55;

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Game {
    /// USE on the pad.
    pub fn board(&mut self) {
        self.won = true;
        self.leaving = LONG;
    }
    /// The results may be shown: out, and the way there is over.
    pub fn away(&self) -> bool {
        self.won && self.leaving <= 0.
    }
    /// 0 at USE, 1 when the page comes.
    fn gone(&self) -> f32 {
        if self.won && self.leaving > 0. {
            1. - self.leaving / LONG
        } else {
            0.
        }
    }
    /// One step of the game. The look turns to the car, the short way round.
    /// True while it lasts: then nothing else in the world moves.
    pub fn depart(&mut self, dt: f32) -> bool {
        if !self.won || self.leaving <= 0. {
            return false;
        }
        self.leaving = (self.leaving - dt).max(0.);
        let to = HOVER + Y * 0.9 - self.b.p - Y * 1.62;
        let round = std::f32::consts::TAU;
        let turn = (to.0.atan2(-to.2) - self.yaw + round / 2.).rem_euclid(round) - round / 2.;
        let near = 1. - (-5. * dt).exp();
        self.yaw += turn * near;
        self.pitch += (-0.12 - self.pitch) * near;
        true
    }
    /// The eyes on their way to the car's door.
    pub fn leaving_eye(&self, usual: V) -> V {
        usual + (HOVER + Y * 0.9 - usual) * (STRIDE * ease(self.gone() / 0.8))
    }
    /// How dark the picture is, 0..1: clear for the first third, black a moment before the page.
    pub fn leaving_dark(&self) -> f32 {
        ease((self.gone() - 0.3) / 0.6)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn out() -> Game {
        let mut g = Game::new();
        g.fate = Fate::Severed;
        g.b.p = EXIT;
        g.menu = false;
        g.board();
        g
    }
    #[test]
    fn the_way_out_ends_with_a_step_to_the_car_and_darkness_and_then_the_page() {
        let mut g = out();
        let first = g.eye();
        assert!(g.won && !g.away() && g.leaving_dark() == 0.);
        let (mut dark, mut steps) = (0., 0);
        while !g.away() {
            g.tick(1. / 120., &[0; 512]);
            steps += 1;
            if g.away() {
                break;
            }
            assert!(g.leaving_dark() >= dark, "it gets lighter again");
            dark = g.leaving_dark();
            assert!(steps < 400, "the page never comes");
        }
        assert!((steps as f32 / 120. - LONG).abs() < 0.02, "{steps} steps");
        assert!(dark > 0.99, "the page cuts in at {dark}");
        // A moment before the end the eyes were on their way to the car and not inside it.
        let mut g = out();
        for _ in 0..170 {
            g.tick(1. / 120., &[0; 512]);
        }
        let (moved, left) = ((g.eye() - first).len(), (HOVER + Y * 0.9 - g.eye()).len());
        assert!(moved > 1. && left > 1., "moved {moved} m, {left} m from the car");
        assert!(g.dir().dot((HOVER + Y * 0.9 - g.eye()).unit()) > 0.9, "does not look at the car");
    }
    #[test]
    fn a_game_saved_on_the_way_out_goes_on_from_there_and_one_won_without_it_is_at_the_page() {
        let mut g = out();
        for _ in 0..60 {
            g.tick(1. / 120., &[0; 512]);
        }
        g.sounds.clear();
        let again: Game = store::decode(&store::encode(&g)).unwrap();
        assert_eq!(again.leaving, g.leaving);
        let mut plain = Game::new();
        plain.won = true;
        assert!(plain.away());
    }
}

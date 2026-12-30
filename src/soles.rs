//! Feet that step: somebody who turns on the spot lifts one foot after the other.
//!
//! The rules turn a person by changing the way they face, by any amount at any moment. Soles
//! cannot do that, they stand on the ground. So every foot remembers which way it points. The
//! body twists above the feet, and once it has turned too far, the foot that lags behind most
//! is lifted, swings after it and comes down, and then the other one. Nobody slides round on a
//! plate any more.
//!
//! This is only for the picture. No rule asks for it, and it is not saved.

/// So far the hips let themselves be twisted before a foot has to follow, in radians.
const LIMIT: f32 = 0.5;
/// A smaller twist is put right as well, but only after standing like that for a while.
const SLIGHT: f32 = 0.13;
const PATIENCE: f32 = 0.8;
/// Nobody can be twisted more than this. A foot drags along then.
const MOST: f32 = 1.15;
/// Seconds for a step on the spot. Whoever spins round is quicker.
const STEP: f32 = 0.30;
/// How far a sole leaves the ground, in metres.
const HEIGHT: f32 = 0.05;

/// The feet of one person, left and then right.
#[derive(Clone, Copy, Debug, Default)]
pub struct Soles {
    /// Which way they point in the world, in radians, and did before the step.
    yaw: [f32; 2],
    from: [f32; 2],
    /// Progress of the step, above zero while a foot is in the air.
    swing: [f32; 2],
    /// Seconds spent slightly twisted.
    waited: f32,
    known: bool,
}

/// The short way from one direction to another.
fn between(from: f32, to: f32) -> f32 {
    let d = (to - from).rem_euclid(std::f32::consts::TAU);
    if d > std::f32::consts::PI { d - std::f32::consts::TAU } else { d }
}

impl Soles {
    /// One step of the simulation. `facing` is where the body looks now. `standing` is false
    /// for everybody whose feet have something better to do: walking, sitting, falling.
    pub fn advance(&mut self, facing: f32, standing: bool, dt: f32) {
        if !self.known {
            *self = Self { yaw: [facing; 2], from: [facing; 2], known: true, ..Self::default() };
        }
        if !standing {
            // The next steps are taken in the new direction anyway.
            let ease = (dt * 9.).min(1.);
            for foot in 0..2 {
                self.yaw[foot] = facing - between(self.yaw[foot], facing) * (1. - ease);
            }
            (self.swing, self.waited) = ([0.; 2], 0.);
            return;
        }
        for foot in 0..2 {
            if self.swing[foot] <= 0. {
                continue;
            }
            let way = between(self.from[foot], facing);
            // The other one must not wait too long either.
            let hurry = (way.abs().max(between(self.yaw[1 - foot], facing).abs()) - LIMIT).max(0.);
            self.swing[foot] += dt / STEP * (1. + 2. * hurry);
            let t = self.swing[foot].min(1.);
            self.yaw[foot] = self.from[foot] + way * t * t * (3. - 2. * t);
            if t >= 1. {
                self.swing[foot] = 0.;
            }
        }
        let off = self.yaw.map(|y| between(y, facing));
        let worst = (off[1].abs() > off[0].abs()) as usize;
        self.waited = if off[worst].abs() > SLIGHT { self.waited + dt } else { 0. };
        if self.swing == [0.; 2] && (off[worst].abs() > LIMIT || self.waited > PATIENCE) {
            // Equal feet: the one on the side of the turn goes first, or the legs would cross.
            let first = if (off[0] - off[1]).abs() < 0.05 { (off[0] < 0.) as usize } else { worst };
            self.from[first] = self.yaw[first];
            self.swing[first] = f32::EPSILON;
        }
        for foot in 0..2 {
            let off = between(self.yaw[foot], facing);
            self.yaw[foot] = facing - off.clamp(-MOST, MOST);
        }
    }

    /// For the picture: how far each foot is turned against the body, in radians, and how
    /// high it is in the air.
    pub fn feet(&self, facing: f32) -> [(f32, f32); 2] {
        [0, 1].map(|foot| {
            let turn = if self.known { between(facing, self.yaw[foot]) } else { 0. };
            let air = (self.swing[foot].min(1.) * std::f32::consts::PI).sin();
            // A tiny correction is a shuffle, not a stride.
            let long = (between(self.from[foot], facing).abs() / LIMIT).clamp(0.35, 1.);
            (turn, HEIGHT * air * long)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;

    /// Turn at the pace of a guard who heard something (Game::turn), and watch the soles.
    fn turn(angle: f32, pace: f32, mut look: impl FnMut(&Soles, f32)) {
        let mut feet = Soles::default();
        let mut facing = 3.;
        feet.advance(facing, true, DT);
        let goal = facing + angle;
        for _ in 0..480 {
            facing += (goal - facing) * (pace * DT);
            feet.advance(facing, true, DT);
            look(&feet, facing);
        }
        for (turn, height) in feet.feet(facing) {
            assert!(turn.abs() < 0.15 && height == 0., "still twisted by {turn} after a turn of {angle}");
        }
    }

    #[test]
    fn whoever_turns_on_the_spot_lifts_the_feet() {
        for angle in [-3.0f32, -1.6, -0.7, 0.3, 0.9, 2.2, 3.1] {
            for pace in [2.6, 5.] {
                let mut before: Option<[f32; 2]> = None;
                turn(angle, pace, |feet, facing| {
                    let now = feet.feet(facing);
                    assert!(now[0].1 == 0. || now[1].1 == 0., "nobody flies");
                    assert!(now.iter().all(|f| f.0.abs() <= MOST + 1e-4), "hips are not that loose");
                    if let Some(old) = before {
                        for foot in 0..2 {
                            // On the ground a sole keeps its direction. Only somebody who spins
                            // round faster than legs can follow drags it a little.
                            let slid = between(old[foot], feet.yaw[foot]).abs();
                            let rushed = now[foot].0.abs() > MOST - 0.01;
                            assert!(feet.swing[foot] > 0. || slid < 1e-4 || rushed || now[foot].0.abs() < 1e-3, "{angle} at {pace}: a foot slid by {slid}");
                        }
                    }
                    before = Some(feet.yaw);
                });
            }
        }
    }

    #[test]
    fn small_turns_of_the_body_leave_the_feet_alone() {
        let mut feet = Soles::default();
        for i in 0..240 {
            feet.advance(0.12 * (i as f32 * DT * 4.).sin(), true, DT);
            assert!(feet.feet(0.).iter().all(|f| f.1 == 0. && f.0.abs() < 0.02));
        }
    }
}

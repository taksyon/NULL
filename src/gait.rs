//! Visual pose derived from resolved fixed-step movement. Never drives physics.
use super::*;

data! {
    /// Leg state of the procedural walk used by the player's own body.
    #[derive(Copy, Default)]
    struct Gait {
        /// Position in the step cycle, 0..1.
        phase: f32,
        /// The same for the imported patrol clip.
        patrol_phase: f32,
        /// Hip rotation relative to the chest, in degrees.
        heading: f32,
        /// Reach of a step, sideways and forward.
        stride: V,
        // The rest are eased 0..1 blends.
        crouch: f32,
        air: f32,
        flight: f32,
    }
}

pub struct Leg {
    pub hip: V,
    pub knee: V,
    pub ankle: V,
}

pub(crate) const BONE: f32 = 0.4;

impl Gait {
    pub fn advance(&mut self, displacement: V, facing: V, ground: bool, crouch: bool, dt: f32) {
        let travel = displacement.flat();
        let speed = travel.len() / dt;
        let blend = (dt * 16.).min(1.);
        self.crouch += (crouch as u8 as f32 - self.crouch) * blend;
        self.air += ((!ground) as u8 as f32 - self.air) * blend;
        // Faster running shortens ground contact instead of cycling the legs
        // at walking stride length. Keep the stance speed equal to travel speed.
        let mut flight = 0.;
        let mut target = O;
        let mut heading = 0.;
        if ground && speed > 0.01 {
            let forward = facing.flat().unit();
            let sideways = V(forward.2, 0., -forward.0);
            let dir = travel.unit();
            let local = V(dir.dot(sideways), 0., dir.dot(forward));
            // One planted half-cycle covers twice the fore/aft reach.
            let reach = (0.17 + speed * 0.022).min(0.26) * (1. - self.crouch * 0.23);
            let cycle = (4. * reach).max(speed / 2.35);
            flight = 0.5 - 2. * reach / cycle;
            self.phase = (self.phase + travel.len() / cycle).fract();
            // Planted ankles in the imported walk move about 4.3 cm
            // per sample over a 48-frame cycle. Reverse for backpedaling.
            let direction = if local.2 < -0.15 { -1. } else { 1. };
            heading = (local.0 * direction)
                .atan2(local.2.abs())
                .to_degrees()
                .clamp(-62., 62.)
                * speed.min(1.);
            self.patrol_phase =
                (self.patrol_phase + direction * travel.len() / 2.06).rem_euclid(1.);
            target = local * (reach * (speed * 2.).min(1.));
        }
        let turn = 320. * dt;
        self.heading += (heading - self.heading).clamp(-turn, turn);
        self.flight += (flight - self.flight) * blend;
        self.stride = self.stride + (target - self.stride) * blend;
    }
    pub fn patrol(&self) -> (f32, f32, f32) {
        (self.patrol_phase, self.stride.len(), self.heading)
    }
    pub fn sway(&self) -> V {
        let angle = self.phase * std::f32::consts::TAU;
        V(
            angle.sin() * 0.042,
            (angle * 2.).cos() * 0.032,
            angle.cos() * 0.073,
        ) * self.stride.len()
    }
    pub fn drop(&self) -> f32 {
        0.235 * self.crouch
            + 0.026 * self.stride.len() / 0.26 * (self.phase * std::f32::consts::TAU).cos().powi(2)
    }
    pub fn leg(&self, side: f32) -> Leg {
        let t = (self.phase + if side < 0. { 0.5 } else { 0. }).fract();
        let stance = 0.5 - self.flight;
        let (sweep, lift) = if t < stance {
            (1. - 2. * t / stance, 0.)
        } else {
            let u = (t - stance) / (1. - stance);
            (
                2. * u * u * (3. - 2. * u) - 1.,
                16. * u * u * (1. - u) * (1. - u),
            )
        };
        let hip = V(side * 0.113, 0.87 - self.drop(), 0.);
        // Keep feet on their own side of the body during lateral movement.
        let ankle = V(
            side * 0.15 + self.stride.0 * sweep * 0.24,
            0.122
                + lift * self.stride.len() * (0.43 + self.flight)
                + self.air * (0.102 + side * 0.053),
            self.stride.2 * sweep + self.air * side * 0.11,
        );
        let axis = ankle - hip;
        let dir = axis.unit();
        let pole = V(side * 0.13, 0., 1.);
        let bend = (pole - dir * dir.dot(pole)).unit();
        let height = (BONE * BONE - axis.dot(axis) * 0.25).max(0.).sqrt();
        let knee = (hip + ankle) * 0.5 + bend * height;
        Leg { hip, knee, ankle }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alternating_support_and_fixed_limb_lengths() {
        for stride in [Z * 0.26, X * 0.26, Z * (-0.26)] {
            for crouch in [0., 1.] {
                for i in 0..120 {
                    let gait = Gait {
                        stride,
                        phase: i as f32 / 120.,
                        crouch,
                        ..Gait::default()
                    };
                    let legs = [gait.leg(-1.), gait.leg(1.)];
                    assert!((legs[0].ankle.1.min(legs[1].ankle.1) - 0.122).abs() < 1e-6);
                    for leg in legs {
                        for bone in [leg.knee - leg.hip, leg.ankle - leg.knee] {
                            assert!((bone.len() - BONE).abs() < 1e-5);
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn patrol_clip_tracks_signed_ground_travel() {
        let mut gait = Gait::default();
        for _ in 0..103 {
            gait.advance(Z * 0.01, Z, true, false, 0.01);
        }
        assert!((gait.patrol().0 - 0.5).abs() < 1e-5);
        gait.advance(Z, Z, false, false, 0.01);
        gait.advance(Z * -0.206, Z, true, false, 0.1);
        assert!((gait.patrol().0 - 0.4).abs() < 1e-5);
    }
    #[test]
    fn sprint_has_flight_and_stops_settle() {
        let mut gait = Gait::default();
        let mut airborne = false;
        for _ in 0..120 {
            gait.advance(Z * (8. / 120.), Z, true, false, 1. / 120.);
            airborne |= gait.leg(-1.).ankle.1.min(gait.leg(1.).ankle.1) > 0.13;
        }
        assert!(airborne);
        for _ in 0..120 {
            gait.advance(O, Z, true, false, 1. / 120.);
        }
        assert!(gait.sway().len() < 1e-6);
        assert!((gait.leg(1.).ankle.1 - 0.122).abs() < 1e-6);
    }
    #[test]
    fn stance_cancels_forward_travel_and_air_freezes_phase() {
        let mut gait = Gait {
            stride: Z * 0.192,
            ..Gait::default()
        };
        let start = gait.leg(1.).ankle;
        gait.advance(Z * 0.01, Z, true, false, 0.01);
        assert!((gait.leg(1.).ankle + Z * 0.01 - start).len() < 1e-5);
        let phase = gait.phase;
        gait.advance(Z * 0.1, Z, false, false, 0.01);
        assert_eq!(phase, gait.phase);
        assert!(gait.leg(1.).ankle.1 > 0.122);
    }
}

//! What a blow does to the body that takes it: the chest is thrown the way the blade goes,
//! the head follows a moment later, and both swing back.
//!
//! This is only for the eyes and comes on top of whatever the person is doing: falling,
//! aiming, running. The rules decide at the press of the key, but the edge needs a moment
//! to arrive (cuts.rs), and so does this.
use super::*;

/// How long it takes in all. Whoever dies of it does not straighten up again: they stay
/// bent until the knees have given way, and lie flat afterwards.
const OVER: f32 = 0.85;
const DYING: f32 = 1.0;

impl Motion {
    /// A blow arrives in `wait` seconds and pushes the chest along `way`, in the world.
    /// A length of 1 is a deep cut.
    pub fn struck(&mut self, way: V, wait: f32) {
        self.blow = way;
        self.blown = -wait;
    }
    /// How far chest and head are thrown right now, in radians.
    pub fn reeling(&self) -> [f32; 2] {
        let ease = |t: f32| {
            let t = t.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let dying = self.act == Act::Fall;
        let swing = |t: f32| match dying {
            _ if t <= 0. => 0.,
            true => ease(t / 0.075) * (1. - ease((t - 0.15) / (DYING - 0.15))),
            // There at once, back like something heavy on a spring.
            false => ease(t / 0.065) * (-t * 3.6).exp() * (t * 6.5).cos() * (1. - ease(t / OVER)),
        };
        // The neck snaps the other way first, because the head stays behind.
        [swing(self.blown) * 0.80, swing(self.blown - 0.06) * 0.85 - swing(self.blown) * 0.35]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing before the edge arrives, a clear jolt after it, and then peace.
    #[test]
    fn a_blow_arrives_late_and_ends() {
        for act in [Act::Idle, Act::Fall] {
            let mut m = Motion::default();
            m.set(act);
            assert_eq!(m.reeling(), [0.; 2]);
            m.struck(X, 0.09);
            let (mut most, mut last) = (0f32, [0f32; 2]);
            for i in 0..150 {
                let now = m.reeling();
                assert!(i > 10 || now == [0.; 2]);
                assert!((now[0] - last[0]).abs() < 0.15 && (now[1] - last[1]).abs() < 0.2, "{i}: {last:?} {now:?}");
                most = most.max(now[0]);
                last = now;
                m.advance(O, Z, 1. / 120.);
            }
            assert!((0.4..0.9).contains(&most), "{most}");
            assert_eq!(last, [0.; 2]);
        }
    }
}

//! What the player's head does by itself: it follows a swing of the blade, jerks back
//! from a shot, bobs along on a ladder, looks at the hands in a hold.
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
    /// The same movement, larger or smaller.
    pub fn times(self, k: f32) -> Nod {
        Nod { up: self.up * k, turn: self.turn * k, roll: self.roll * k, shift: self.shift * k }
    }
}
impl std::ops::Add for Nod {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Nod { up: self.up + b.up, turn: self.turn + b.turn, roll: self.roll + b.roll, shift: self.shift + b.shift }
    }
}

thread_local!(static CALM: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
/// Follows the option LIGHTNING / SOFT. Called once per picture. Whoever cannot take
/// flashes had better not be shaken either.
pub fn calm(yes: bool) {
    CALM.set(yes);
}

/// Seconds until the kick of a shot is forgotten.
const KICK: f32 = 0.45;

impl Game {
    /// Everything that moves the head right now. Nothing in third person, in a stolen
    /// camera or behind a menu.
    pub fn nod(&self) -> Nod {
        if self.third || self.remote.is_some() || self.menu || self.at_play() {
            return Nod::NONE;
        }
        let (up, back) = self.recoil();
        // Behind the lens the head is held still, because its middle is the crosshair of the
        // launcher. Only the blow of a shot is seen for a moment, as far on the glass at every
        // step of the zoom, and it is over before the next round can leave.
        if self.optic > 0.5 {
            let kick = self.nod_shot().times(if CALM.get() { 1. } else { 4. });
            return if self.poise.fired < KICK { kick.times((self.optic * 2. - 1.) * self.nodding / self.oculus.power()) } else { Nod::NONE };
        }
        let all = Nod { up, shift: Z * -back, ..Nod::NONE }
            + self.nod_swing()
            + self.nod_shot()
            + self.nod_line()
            + self.nod_climb()
            + self.nod_drop()
            + self.nod_throw()
            + self.nod_hold()
            + self.nod_slay();
        // HEAD MOVEMENT in the options.
        all.times(self.nodding * (1. - 2. * self.optic) / self.oculus.power())
    }
    /// Where the picture is taken from and which way it looks: place, yaw, pitch, roll.
    /// The drawing and the marks on the display both start from here.
    pub fn sight(&self) -> (V, f32, f32, f32) {
        let n = self.nod();
        let (d, r) = (self.dir(), self.right());
        let up = V(r.1 * d.2 - r.2 * d.1, r.2 * d.0 - r.0 * d.2, r.0 * d.1 - r.1 * d.0);
        let e = self.camera() + r * n.shift.0 + up * n.shift.1 + d * n.shift.2;
        (e, self.yaw + n.turn, self.pitch + n.up, n.roll + self.upset())
    }
    /// The blade: the head goes along with the cut, differently for each (cuts.rs).
    fn nod_swing(&self) -> Nod {
        self.poise.cuts.nod(self.poise.swing).times(if CALM.get() { 0.4 } else { 1. })
    }
    /// How much the view widens with a cut, as a part of its width.
    pub fn lunge(&self) -> f32 {
        if self.third || self.remote.is_some() || self.menu || self.at_play() || CALM.get() {
            return 0.;
        }
        0.055 * self.poise.cuts.lunge(self.poise.swing) * self.nodding.min(1.) * (1. - self.optic)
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
        let t = p.fired;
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
    /// Ladders, pipes and ledges. The hands are in holds.rs, this keeps time with them.
    fn nod_climb(&self) -> Nod {
        let (c, l) = (&self.climber, &self.ledge);
        if c.grip < 0.001 && c.caught > 1. && l.tall <= 0. {
            return Nod::NONE;
        }
        let soft = |t: f32| {
            let t = t.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        // Whatever moved the body goes on for a moment after the hands have caught it,
        // and is then pulled back. The arms are springs.
        let spring = |v: V, t: f32| V(v.0 * 0.5, v.1, v.2 * 0.5) * (t * (-t / 0.055).exp());
        let mut n = Nod::NONE;
        // First everything in the world, `off` from where the eyes usually are.
        let mut off = O;
        if c.caught < 1. {
            off = off + spring(c.jolt, c.caught);
        }
        let route = if c.line.is_none() { pipes::ROUTES.get(c.last) } else { None };
        if let Some(r) = route {
            // Farther from the wall, or the rungs would touch the nose. The head hangs
            // under the arm that carries, and dips before each pull.
            let w = c.grip;
            off = off + (r.out * 0.13 + r.left() * (0.022 * c.sway)) * w;
            n.roll -= 0.026 * c.sway * w;
            n.up -= 0.014 * (1. - self.pull()) * w;
            // Hanging still gets tiring.
            let tired = soft((c.rest - 0.4) / 2.) * w;
            let t = self.poise.clock;
            off.1 -= (0.010 + 0.006 * (t * 1.9).sin()) * tired;
            n.roll += 0.007 * (t * 1.13).sin() * tired;
            n.up += 0.005 * (t * 1.9 + 0.8).sin() * tired;
        } else {
            // On a rope the whole body swings below the hands. The arms are bent, and the
            // head is up between them, where the eyes can see both fists.
            let t = self.poise.clock;
            n.roll += 0.020 * (t * 3.1).sin() * c.grip;
            if let Some(way) = self.line_way() {
                off = off + (Y * (0.18 + 0.008 * (t * 6.2).sin()) - way.flat().unit() * 0.12) * c.grip;
            }
        }
        if l.tall > 0. {
            let settle = 1. - soft(l.after / 0.34);
            let hard = if l.high() { 1. } else { 0.75 };
            off = off + spring(l.jolt, l.t);
            // Away from the wall at first, to see the hands, then over the edge. That the
            // eyes stay low meanwhile is `kneeling` in holds.rs.
            let above = l.edge.1 - self.b.p.1 - 1.5;
            let hangs = soft(l.t / 0.10) * soft((above + 0.35) / 0.5);
            off = off + l.ahead * (0.05 * soft((l.up - 0.5) / 0.5) * (1. - soft(l.over)) - 0.11 * hangs) * settle;
            // The chest slides over the edge before anybody kneels: while the body still
            // comes up, the eyes slow down half a metre above the hands. They follow once
            // the hips are over, and the last bit when both feet stand.
            let above = (self.eye().1 - l.edge.1 - 0.42).max(0.);
            let stays = above * above / (above + 0.26) * soft(l.t / 0.16) * if l.high() { 1. } else { 0.4 };
            off.1 -= stays.min(0.44) * (1. - 0.4 * soft((l.over - 0.35) / 0.6)) * settle;
            // Everybody looks where they put their hands. Only as far as it takes to see
            // them at the lower edge of the picture.
            let d = l.edge + l.ahead * 0.20 - self.eye() - Y * off.1;
            let down = (-d.1).atan2(d.dot(l.ahead).max(0.25)) + self.pitch;
            let hands = soft(l.w[0].max(l.w[1]));
            // While the body goes over them they are almost under the chin, and the head
            // bows a little deeper to keep them in sight until they let go.
            n.up -= (down - 0.45).clamp(0., 0.32 + 0.13 * soft(l.over / 0.5)) * hands;
            let over = soft((l.up - 0.2) / 0.5) * (1. - soft((l.over - 0.1) / 0.9));
            n.roll += 0.060 * hard * over * settle;
        }
        let (d, r) = (self.dir(), self.right());
        let up = V(r.1 * d.2 - r.2 * d.1, r.2 * d.0 - r.0 * d.2, r.0 * d.1 - r.1 * d.0);
        n.shift = V(off.dot(r), off.dot(up), off.dot(d));
        n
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
        // The arm is thrown up over the shoulder, and the head gets some of that.
        let flung = (4. * self.poise.dive * (1. - self.poise.dive)).powi(2);
        // An empty landing: the knees punch the head down, and the blade tears it along to the
        // left. Both come back as on a hard spring, like after every other cut (cuts.rs).
        let back = |t: f32| {
            let t = t.max(0.);
            (-15. * t).exp() * ((14. * t).cos() + 15. / 14. * (14. * t).sin())
        };
        let t = self.plunge.landed;
        let blow = soft(t / 0.035) * back(t - 0.035);
        let after = if self.plunge.cut > 1. { 0. } else { soft((self.plunge.cut - 0.060) / 0.050) * back(self.plunge.cut - 0.110) };
        let shake = if t > 1. { 0. } else { soft(t / 0.012) * (-t / 0.050).exp() };
        let fall = Nod {
            up: -0.075 * dive + 0.022 * flung - 0.070 * blow + (t * 150.).sin() * 0.012 * shake,
            turn: 0.012 * dive + 0.010 * flung - 0.050 * after + (t * 127. + 1.).sin() * 0.008 * shake,
            roll: 0.018 * dive + 0.030 * flung - 0.075 * after + (t * 163.).cos() * 0.012 * shake,
            shift: Y * (-0.06 * blow) + V(-0.014, 0., 0.03) * after,
        };
        // Landing on somebody (finisher.rs) punches the head down. The neck is a spring: it
        // comes back within a tenth of a second, a little too far, and rests.
        let Some(f) = self.finish else { return fall };
        let spring = |t: f32| if t <= 0. { 0. } else { (t / 0.016).min(1.) * (-t / 0.065).exp() * (t * 21.).cos() };
        let hard = 0.65 + 0.35 * f.hard;
        // First the blow, while the world stands still. Then the floor, and at the end the
        // blade that comes free all at once.
        let hit = spring(f.since) * hard;
        let floor = if f.blow == finisher::Blow::Glance { 0. } else { spring(f.t - f.down()) * hard };
        let torn = if f.blow == finisher::Blow::Blade { spring(f.t - finisher::OUT) } else { 0. };
        let punch = Nod {
            up: -0.120 * hit - 0.062 * floor + 0.040 * torn,
            turn: 0.018 * hit + 0.020 * torn,
            roll: 0.040 * hit - 0.026 * floor + 0.034 * torn,
            shift: V(0.010, -0.060, 0.030) * hit + V(-0.006, -0.040, 0.) * floor + V(0.012, 0.014, -0.030) * torn,
        };
        fall + punch.times(soft(f.weight))
    }
    /// Holding somebody by the throat. Their head would hide both arms, so the eyes rise a
    /// little and look down at what the hands are doing. Never backwards: behind the player
    /// there may be a wall with a lamp on it.
    fn nod_hold(&self) -> Nod {
        let w = self.poise.grab.clamp(0., 1.);
        let w = w * w * (3. - 2. * w);
        // Only as far as it takes: whoever looks down already sees enough.
        let down = (self.pitch + 0.20).clamp(0., 0.24);
        Nod { up: -down * w, roll: 0.02 * w, shift: V(0.04, 0.07, 0.) * w, ..Nod::NONE }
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
                // No jumps from one step to the next. The blade throws the head, a shot only kicks it.
                let most = if key == 9 { 0.034 } else { 0.02 };
                assert!((n.up - last.up).abs() < most && (n.turn - last.turn).abs() < most && (n.roll - last.roll).abs() < most, "{key}: {last:?} {n:?}");
                last = n;
            }
            assert!(last.up.abs() + last.turn.abs() + last.roll.abs() + last.shift.len() < 0.002, "{key}: {last:?}");
        }
    }

    /// A cut is over for the head long before the next one may begin, whatever the blade ran
    /// into, and the eyes look exactly where the mouse put them. Who has chosen LIGHTNING /
    /// SOFT gets less than half of it.
    #[test]
    fn a_cut_throws_the_head_hard_and_lets_go_of_it_at_once() {
        for &stroke in cuts::Stroke::ALL {
            for (met, far) in [(cuts::Met::Air, 0.), (cuts::Met::Flesh, 1.), (cuts::Met::Steel, 0.), (cuts::Met::Steel, 1.)] {
                let mut g = Game::new();
                g.menu = false;
                g.cut_as(stroke);
                g.cut_meets(met, far);
                let size = |n: Nod| n.up.abs() + n.turn.abs() + n.roll.abs();
                let at = |g: &mut Game, i: usize| {
                    g.poise.swing = i as f32 / 240.;
                    size(g.nod())
                };
                let most = (0..60).map(|i| at(&mut g, i)).fold(0., f32::max);
                assert!((0.032..0.24).contains(&most), "{stroke:?} {met:?}: {most}");
                calm(true);
                let gentle = (0..60).map(|i| at(&mut g, i)).fold(0., f32::max);
                calm(false);
                assert!(gentle < 0.5 * most);
                // From a third of a second on nobody can see it any more, and then it is nothing.
                let left = (76..240).map(|i| at(&mut g, i)).fold(0., f32::max);
                assert!(left < 0.012, "{stroke:?} {met:?}: {left} left");
                assert!(at(&mut g, 144) < 0.001 && at(&mut g, 260) == 0. && g.lunge() == 0.);
            }
        }
    }

    /// In a hold the eyes rise and look at the hands, and afterwards they are where the
    /// mouse left them. Looking down already, or up at the sky, nothing jumps either. They
    /// never go back, where there may be a wall.
    #[test]
    fn the_head_looks_at_the_hands_in_a_hold_and_returns() {
        for pitch in [0.5, 0., -0.6] {
            let mut g = Game::new();
            g.menu = false;
            g.guards.truncate(1);
            g.pitch = pitch;
            let mut last = g.nod();
            let mut most: f32 = 0.;
            for i in 0..360 {
                g.grab = (i < 180).then_some((0, 9.));
                g.perform(O, 1. / 120.);
                let n = g.nod();
                assert!((n.up - last.up).abs() < 0.03 && (n.shift - last.shift).len() < 0.02, "{pitch} {i}: {last:?} {n:?}");
                most = most.max(n.shift.len());
                last = n;
                if i == 179 {
                    assert!(n.shift.1 > 0.06 && n.shift.2 == 0. && n.up <= 0. && n.up > -0.25, "{pitch}: {n:?}");
                    assert!(pitch < -0.2 || pitch + n.up < pitch - 0.15, "{pitch}: {n:?}");
                }
            }
            assert!(most < 0.16 && last.up.abs() + last.roll.abs() + last.shift.len() < 0.002, "{pitch}: {last:?}");
        }
    }

    /// HEAD MOVEMENT in the options makes all of it smaller, down to nothing.
    #[test]
    fn the_head_can_be_told_to_keep_still() {
        let mut g = Game::new();
        g.menu = false;
        g.attack(true);
        g.poise.swing = 0.13;
        let full = g.nod();
        assert!(full.roll.abs() > 0.02);
        g.nodding = 0.5;
        assert!((g.nod().roll - full.roll * 0.5).abs() < 1e-6);
        g.nodding = 0.;
        let n = g.nod();
        assert!(n.up == 0. && n.turn == 0. && n.roll == 0. && n.shift.len() == 0.);
    }

    /// Up a ladder, a catch in midair, and over ledges: nothing jumps, and in the end the
    /// eyes are back where they belong.
    #[test]
    fn climbing_moves_the_head_smoothly() {
        const DT: f32 = 1. / 120.;
        let r = &pipes::ROUTES[1];
        for case in 0..5 {
            let mut g = if case < 2 { Game::new() } else { crate::tests::arena() };
            g.menu = false;
            g.guards.truncate(1);
            g.pitch = 0.;
            if case < 2 {
                g.b = body(r.hang(r.foot.1 + 0.02) + r.out * [0.2, 1.6][case]);
                g.yaw = (-r.out.0).atan2(r.out.2);
            } else {
                let top = [1., 1.7, 2.6][case - 2];
                g.b = body(V(0., 0., 25.));
                g.yaw = 0.;
                g.w.push(Block::new(V(0., top * 0.5, 20.), V(4., top * 0.5, 4.)));
            }
            g.b.ground = true;
            let mut last = g.nod();
            for i in 0..600 {
                let mut down = [0; 512];
                down[26] = (i < 200 && !(case > 1 && g.mantle.is_some())) as u8;
                down[44] = (i < 60 && case > 0) as u8;
                // Let go of the ladder with the key for crouching.
                down[224] = (case < 2 && i >= 260) as u8;
                g.tick(DT, &down);
                let n = g.nod();
                assert!(n.up.abs() < 0.46 && n.turn == 0. && n.roll.abs() < 0.12 && n.shift.len() < 0.45, "{case} {i}: {n:?}");
                let jump = (n.up - last.up).abs().max((n.roll - last.roll).abs());
                assert!(jump < 0.035 && (n.shift - last.shift).len() < 0.05, "{case} {i}: {last:?} {n:?}");
                last = n;
            }
            assert!(last.up.abs() + last.roll.abs() + last.shift.len() < 0.002, "{case}: {last:?}");
        }
    }
}

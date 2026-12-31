//! The Protector: a bodyguard with a copy of what the player carries.
//!
//! Voss had the wing burned that made NULL, and kept the coils. One man wears
//! them now. He differs from other guards in three ways:
//!
//! * `escort`: he has no round of his own. He goes where Voss goes and stands with
//!   his back to him, a few metres away.
//! * `blink`: in a fight he does what the player does, fading out here and arriving
//!   next to them. That reaches ledges and ducts no other guard can walk to.
//! * `warded`: a field in front of him takes one blow or bullet and then needs a
//!   moment. After a jump it is down as well, so the time to strike is when he lands.
//!
//! EMP empties the coils, current goes straight through the field, foam keeps him
//! where he is, and a lure draws him away from Voss.
use super::*;

/// How far behind Voss he walks, and how far away he stands.
const HEEL: f32 = 2.6;
const WATCH: f32 = 4.2;
/// Distances worth a jump, in metres.
const NEAR: f32 = 4.;
const FAR: f32 = 17.;
/// Seconds of fading before he is gone, which is the player's warning.
pub const FADE: f32 = 0.55;
/// Seconds between jumps, and how long the field is down after one.
const COIL: f32 = 5.;
const BARE: f32 = 1.5;

impl Game {
    /// Stay close to Voss. Returns false if there is nobody left to protect.
    pub fn escort(&mut self, i: usize, dt: f32) -> bool {
        let Some(voss) = self.guards.first().filter(|v| v.boss && v.up()) else { return false };
        let (at, walking) = (voss.b.p, voss.motion.speed > 0.4);
        let g = &self.guards[i];
        let (here, since) = (g.b.p, g.since);
        let far = (at - here).len();
        // A little slack once he stands, or he would shuffle with every step.
        let slack = if g.motion.act == Act::Idle { 0.9 } else { 0. };
        let limit = if walking { HEEL } else { WATCH } + slack;
        let sight = far < 1.6 || visible(&self.w, g.head(), at + Y * 1.5);
        if far > limit || !sight {
            let walk = g.role.stats().walk;
            let speed = if far > 9. { 3.6 } else if far > limit + 1. { walk * 1.4 } else { walk };
            self.go(i, at, speed, dt);
            return true;
        }
        self.halt(i, dt);
        // Eyes on everything except the man he guards.
        let out = (here - at).flat().unit();
        let sweep = (since * 0.37 + i as f32).sin() * 1.15;
        let (s, c) = sweep.sin_cos();
        self.turn(i, V(out.0 * c + out.2 * s, 0., out.2 * c - out.0 * s), dt, 1.5);
        self.guards[i].motion.set(Act::Idle);
        true
    }

    /// Wind down the coils and the field, and what the player sees of a jump.
    pub fn coils(&mut self, i: usize, dt: f32) {
        let g = &mut self.guards[i];
        g.coil = (g.coil - dt).max(0.);
        g.bare = (g.bare - dt).max(0.);
        if g.stun > 0. || !g.up() || g.mind != Mind::Combat {
            g.phase = 0.;
        }
        // Torn while he fades, and again for a moment after he arrived.
        g.motion.flicker = (g.motion.flicker - dt * 2.6).max(g.phase / FADE).clamp(0., 1.);
    }

    /// Jump to the player if that makes sense. Returns whether he is busy with it.
    pub fn blink(&mut self, i: usize, dt: f32, scene: &[Block]) -> bool {
        let g = &self.guards[i];
        let to = self.b.p - g.b.p;
        if g.phase <= 0. {
            let ready = g.sees && g.coil <= 0. && g.glued <= 0. && g.b.ground;
            if !ready || !(NEAR..FAR).contains(&to.len()) {
                return false;
            }
            let at = g.head();
            self.sounds.push(Cue::Charge(at));
            self.guards[i].aim = 0.;
        }
        self.halt(i, dt);
        self.turn(i, to, dt, 9.);
        let g = &mut self.guards[i];
        g.motion.set(Act::Alert);
        g.phase += dt;
        if g.phase < FADE {
            return true;
        }
        g.phase = 0.;
        // Out of sight in time? Then he stays where he is and has to try again.
        let goal = if g.sees { self.foothold(i, scene) } else { None };
        let Some(p) = goal else {
            self.guards[i].coil = 1.6;
            return true;
        };
        let from = self.guards[i].b.p;
        self.shards(from);
        self.shards(p);
        let slow = COIL * (0.8 + 0.5 * chance(self.beat));
        let face = (self.b.p - p).flat().unit();
        let g = &mut self.guards[i];
        g.b.p = p;
        g.b.v = O;
        g.b.ground = true;
        g.face = face;
        g.path.clear();
        (g.repath, g.stuck) = (0., 0.);
        // Time to react: he has to find his feet before he can strike.
        g.fire = 0.5;
        (g.coil, g.bare) = (slow, BARE);
        g.motion.flicker = 1.;
        self.sounds.push(Cue::Blink(p + Y));
        self.blinks += 1;
        true
    }

    /// Room for him next to the player, in view if possible: he wants to be seen.
    fn foothold(&self, i: usize, scene: &[Block]) -> Option<V> {
        let feet = self.b.p;
        let size = self.guards[i].size();
        let ahead = self.dir().flat().unit();
        let near = near(scene, feet, V(3., 2., 3.), 1.);
        let mut spots = Vec::new();
        for reach in [1.7, 1.25, 2.4] {
            for k in 0..12 {
                let (s, c) = (k as f32 * std::f32::consts::TAU / 12.).sin_cos();
                let d = V(s, 0., c);
                let above = feet + d * reach + Y;
                // The floor there, no more than a big step up or down.
                let drop = near.iter().map(|b| b.ray(above, Y * -1.)).fold(f32::MAX, f32::min);
                if !(0.2..2.).contains(&drop) {
                    continue;
                }
                let p = above - Y * (drop - 0.01);
                let body = bounds(p + Y * 0.02, size);
                let free = !near.iter().any(|b| b.overlaps(body));
                if free && visible(&near, feet + Y * 1.2, p + Y * 1.2) {
                    spots.push((d.dot(ahead) - reach * 0.4, p));
                }
            }
        }
        spots.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, p)| p)
    }

    /// What is left hanging in the air where somebody jumped.
    fn shards(&mut self, feet: V) {
        for k in 0..34u32 {
            let r = |n: u32| chance(self.beat.wrapping_mul(7) + k * 5 + n) * 2. - 1.;
            let p = feet + V(r(0) * 0.3, 0.95 + r(1) * 0.85, r(2) * 0.3);
            let v = V(r(3), r(4) * 0.5, r(0)) * 2.2;
            self.fx.push((p, v, 0.25 + 0.2 * r(1).abs(), 0xffe2a0));
        }
    }

    /// Does his field take this blow? It covers his front and holds once.
    pub fn warded(&mut self, i: usize) -> bool {
        let g = &self.guards[i];
        let front = g.face.dot((self.eye() - g.b.p).flat()) > 0.;
        if g.role != Role::Protector || !front || g.bare > 0. || g.stun > 0. {
            return false;
        }
        let at = g.b.p + Y * 1.25 + g.face * 0.45;
        for k in 0..16u32 {
            let r = |n: u32| chance(self.beat.wrapping_mul(5) + k * 3 + n) * 2. - 1.;
            self.fx.push((at + V(r(0), r(1), r(2)) * 0.35, V(r(1), r(2), r(0)) * 1.4, 0.2, 0xffe2a0));
        }
        let known = self.b.p;
        let g = &mut self.guards[i];
        g.bare = BARE;
        g.alert = 1.;
        g.known = known;
        g.motion.flicker = 0.45;
        self.sounds.push(Cue::Ward(at));
        self.say("HIS FIELD TOOK IT   /   IT IS DOWN FOR A MOMENT");
        true
    }

    /// Somebody a dead company still pays. They stop fighting after the broadcast.
    pub fn retained(&self, i: usize) -> bool {
        matches!(self.guards[i].role, Role::Warden | Role::Protector)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const NONE: [u8; 512] = [0; 512];
    const DT: f32 = 1. / 120.;

    /// Only Voss and his Protector take part.
    fn duo() -> (Game, usize) {
        let mut g = Game::new();
        g.menu = false;
        let i = g.guards.iter().position(|b| b.role == Role::Protector).expect("a Protector in the cast");
        for (j, b) in g.guards.iter_mut().enumerate() {
            if j != i && j != 0 {
                (b.sleep, b.found, b.missed) = (true, true, true);
            }
        }
        for c in &mut g.cams {
            c.off = 9999.;
        }
        (g, i)
    }

    #[test]
    fn he_stays_with_voss_all_evening() {
        let (mut g, i) = duo();
        g.cloak = 1e9;
        g.b.p = V(0., 0., 15.);
        let (mut away, mut storeys) = (0, Vec::new());
        for n in 0..120 * 300 {
            g.tick(DT, &NONE);
            let (v, p) = (g.guards[0].b.p, g.guards[i].b.p);
            // A door or a flight of stairs in between for a while is fine.
            away += ((v - p).len() > 9.) as i32;
            if n % 600 == 0 {
                storeys.push((p.1 / 5.).round() as i32);
            }
        }
        storeys.sort();
        storeys.dedup();
        assert!(storeys.len() > 1, "he never left the storey {storeys:?}");
        assert!(away < 120 * 45, "alone for {} s", away / 120);
    }

    #[test]
    fn he_jumps_to_the_player_even_onto_a_ledge() {
        let (g, i) = duo();
        let floor = FLOOR[5];
        for up in [0., 2.4] {
            let mut g = g.clone();
            g.guards[0].b.p = V(13., floor, -66.);
            g.guards[i].b.p = V(-8., floor, -50.);
            g.guards[i].face = X;
            g.guards[i].mind = Mind::Combat;
            g.guards[i].alert = 1.;
            // On the ground, or on a shelf far above everybody's reach.
            let feet = V(2., floor + up, -51.);
            if up > 0. {
                g.w.push(Block { p: feet - Y * 0.1, h: V(1.2, 0.1, 2.5), kind: Kind::Steel });
            }
            let mut landed = None;
            for _ in 0..120 * 9 {
                g.b.p = feet;
                g.b.v = O;
                g.b.ground = true;
                g.hp = 100.;
                g.tick(DT, &NONE);
                if g.blinks > 0 {
                    landed = Some(g.guards[i].b.p);
                    break;
                }
            }
            let p = landed.expect("he never jumped");
            assert!((p - feet).flat().len() < 2.6 && (p.1 - feet.1).abs() < 0.3, "landed at {p:?} for {feet:?}");
            assert!(g.guards[i].bare > 1. && g.guards[i].fire > 0.4, "no opening after the jump");
        }
    }

    #[test]
    fn the_field_takes_one_blow_and_emp_takes_the_field() {
        let (mut g, i) = duo();
        let at = V(0., FLOOR[5], -50.);
        g.guards[i].b.p = at;
        g.guards[i].face = Z;
        g.b.p = at + Z * 1.4;
        assert!(g.warded(i) && !g.warded(i), "it holds once");
        g.guards[i].bare = 0.;
        g.b.p = at - Z * 1.4;
        assert!(!g.warded(i), "it covers his back");
        g.b.p = at + Z * 1.4;
        g.guards[i].stun = 1.;
        assert!(!g.warded(i), "it holds while he is dazed");
    }
}

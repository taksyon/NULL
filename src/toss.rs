//! Bottles and cans: things to pick up and throw.
//!
//! They lie around wherever people drink something. The use key takes one in the
//! right hand, either attack throws it, and the use key again puts it down.
//!
//! What they are good for is up to the player. A bottle bursts with a noise that
//! brings guards to have a look, a can clatters and rolls. Either one makes a guard
//! stagger for a moment, puts out a lamp, or knocks a camera off its target. Impulse
//! and explosions throw them about as well, and a bolt from the launcher bursts a
//! bottle from across the room.
use super::*;
use crate::combat::face_of;

data! {
    enum Junk { Bottle, Can }
}
impl Junk {
    /// Half the height, and the radius.
    pub fn size(self) -> (f32, f32) {
        match self {
            Junk::Bottle => (0.14, 0.036),
            Junk::Can => (0.061, 0.033),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Junk::Bottle => "BOTTLE",
            Junk::Can => "CAN",
        }
    }
}

data! {
    /// One bottle or can.
    #[derive(Copy, Debug, PartialEq)]
    struct Bit {
        kind: Junk,
        /// Which label it has, 0..4.
        label: u8,
        /// Its middle, and how fast it moves.
        p: V,
        v: V,
        /// The way its top points, and the turning around some axis in rad/s.
        up: V,
        spin: V,
        /// Lying still. It costs nothing until something moves it.
        still: bool,
        /// Thrown by the player and has not hit anything yet: from where?
        from: Option<V>,
        /// Seconds the rag in its neck still burns, 0 for a bottle that is not lit.
        lit: f32,
    }
}

/// Metres per second out of the hand.
const THROW: f32 = 15.;
/// Pull downwards while flying. Less than for people, or nothing would get far.
pub const DROP: f32 = 12.;
/// A bottle that meets something faster than this bursts.
const BURST: f32 = 3.2;
/// How far the hand reaches.
const REACH: f32 = 1.7;
/// How far away the noise is heard: a bottle bursting, and a can at full speed.
const SMASH_NOISE: f32 = 13.;
const CAN_NOISE: f32 = 8.;

/// Where they lie at the start: the floor of the storey, then kind, x and z. They
/// drop onto whatever is highest there, like everything in clutter.rs.
const PLACES: &[(f32, &[(Junk, f32, f32)])] = {
    use Junk::*;
    &[
        // The alley, the stacks and the night market.
        (0., &[
            (Bottle, -28.4, -14.7), (Can, -28.1, -13.3), (Bottle, -28.8, -23.3), (Can, -19.7, -47.4), (Bottle, -19.6, -63.1),
            (Can, -26.3, -58.1), (Bottle, -28.5, 4.4), (Can, -5.0, 14.3), (Bottle, 5.0, 13.7), (Can, -12.3, 17.4), (Bottle, 12.5, 18.4),
            (Bottle, 28.9, 15.6), (Bottle, 28.9, 15.25), (Can, 28.3, 14.9), (Can, 23.5, 11.3), (Bottle, 23.8, 8.7),
            (Bottle, 28.5, 5.2), (Can, 28.7, 2.7), (Can, 23.4, -0.8), (Bottle, 23.7, -3.1), (Can, 28.6, -6.9), (Bottle, 28.62, -9.35),
            (Bottle, 23.5, -12.65), (Bottle, 23.75, -12.7), (Can, 23.6, -15.2), (Can, 29.3, 18.1), (Bottle, 20.9, -5.7),
        ]),
        // The dead station and the machines below the tower.
        (UNDER, &[
            (Bottle, -34.8, -20.1), (Bottle, -33.3, -19.9), (Can, -33.55, -20.25), (Can, -30.3, -14.2), (Bottle, -35.9, -8.6),
            (Can, -35.0, -5.7), (Bottle, -30.1, -28.3), (Can, 7.5, -55.4), (Bottle, 9.2, -45.7), (Can, -24.9, -36.0),
        ]),
        // Reception, security and the café.
        (FLOOR[0], &[
            (Can, 1.7, -43.5), (Can, -16.95, -51.0), (Bottle, 16.4, -54.6), (Bottle, 16.55, -54.3), (Can, 16.3, -53.6),
            (Bottle, 11.75, -53.2), (Can, 15.35, -48.65),
        ]),
        // Offices.
        (FLOOR[1], &[
            (Can, -14.03, -43.02), (Can, 9.17, -43.1), (Can, -9.2, -37.3), (Can, 14.97, -37.62), (Bottle, -0.7, -39.7), (Bottle, 13.9, -49.9), (Bottle, 13.7, -53.6),
        ]),
        // Laboratories.
        (FLOOR[2], &[(Bottle, 13.75, -53.2), (Can, 13.62, -50.0), (Bottle, -11.8, -50.4)]),
        // Servers.
        (FLOOR[3], &[(Can, -16.4, -51.1), (Can, -16.65, -50.9), (Can, -12.5, -50.3), (Can, 12.8, -52.0)]),
        // The board room and the bar.
        (FLOOR[4], &[
            (Bottle, -13.5, -50.6), (Bottle, 16.0, -53.95), (Bottle, 15.85, -52.55), (Bottle, 16.1, -52.25), (Bottle, 16.0, -50.4),
            (Bottle, 11.95, -55.75), (Can, 1.35, -67.75),
        ]),
        // The penthouse.
        (FLOOR[5], &[(Bottle, -7.35, -44.7), (Bottle, 8.45, -44.5), (Bottle, 1.45, -61.8)]),
        // Lethe House: the bridge, the ground floor, the galleries and the roof.
        (0., &[
            (Bottle, 36.5, -26.3), (Can, 37.65, -26.4), (Bottle, 38.0, -26.3), (Bottle, 48.1, -17.1), (Can, 48.2, -18.3),
            (Bottle, 56.1, -19.7), (Can, 55.6, -21.9), (Bottle, 51.9, -28.2), (Can, 60.6, -24.2),
        ]),
        (FLOOR[1], &[(Can, 54.15, -13.75), (Bottle, 49.9, -21.6), (Can, 52.9, -32.6)]),
        (FLOOR[2], &[(Bottle, 61.2, -20.0), (Bottle, 60.8, -19.5), (Can, 50.0, -22.0), (Bottle, 56.4, -17.6), (Bottle, 54.0, -36.4)]),
        (FLOOR[3], &[(Can, 60.8, -24.9), (Bottle, 58.4, -30.6)]),
        (level::homes::ROOF, &[(Can, 45.7, -24.3), (Bottle, 60.2, -24.2), (Bottle, 60.5, -25.8), (Bottle, 57.2, -12.8)]),
    ]
};

/// Set out all of them.
pub fn lay_out(l: &Level) -> Vec<Bit> {
    let mut out = Vec::new();
    for (floor, list) in PLACES {
        for &(kind, x, z) in *list {
            let n = out.len() as u32 * 7;
            let under = l.w.iter().filter(|b| (b.p.0 - x).abs() < b.h.0 && (b.p.2 - z).abs() < b.h.2 && b.top() < floor + 1.4);
            let top = under.map(|b| b.top()).fold(-99., f32::max);
            let (half, r) = kind.size();
            // On a table they stand. On the floor most of them have been kicked over.
            let toppled = top < floor + 0.1 && chance(n + 3) < 0.65;
            let a = chance(n + 1) * std::f32::consts::TAU;
            let up = if toppled { V(a.sin(), 0., a.cos()) } else { Y };
            out.push(Bit {
                kind,
                label: (chance(n + 2) * 3.99) as u8,
                p: V(x, top + if toppled { r } else { half }, z),
                v: O,
                up,
                spin: O,
                still: true,
                from: None,
                lit: 0.,
            });
        }
    }
    out
}

fn cross(a: V, b: V) -> V {
    V(a.1 * b.2 - a.2 * b.1, a.2 * b.0 - a.0 * b.2, a.0 * b.1 - a.1 * b.0)
}

impl Bit {
    /// Half its height as it lies or stands now.
    fn low(&self) -> f32 {
        let (half, r) = self.kind.size();
        let tilt = self.up.1.abs();
        half * tilt + r * (1. - tilt * tilt).max(0.).sqrt()
    }
    /// Get it moving.
    pub fn shove(&mut self, v: V, seed: u32) {
        if v == O {
            return;
        }
        self.v = self.v + v;
        self.still = false;
        let r = |i: u32| chance(seed + i) * 2. - 1.;
        self.spin = V(r(0), r(1), r(2)) * (4. + v.len());
    }
}

impl Game {
    /// Bottles and cans within reach of the hand, for the use key. One that was just thrown is
    /// not on offer before it has hit something.
    pub fn offers(&self) -> impl Iterator<Item = (usize, V)> + '_ {
        let busy = self.carry.is_some() || self.grab.is_some();
        let lies = move |b: &Bit| !busy && b.from.is_none();
        self.bits.iter().enumerate().filter(move |b| lies(b.1)).map(|(i, b)| (i, b.p)).filter(|b| (b.1 - self.eye()).len() < REACH + 1.)
    }
    /// Take one. Whatever was in the hand is put down in its place.
    pub fn grasp(&mut self, i: usize) {
        let taken = self.bits.swap_remove(i);
        self.put_down();
        self.held = Some(taken);
        self.sounds.push(if taken.kind == Junk::Bottle { Cue::Clink(taken.p) } else { Cue::Pickup });
        self.say(&format!("{}   /   [BLADE] TO THROW   [USE] TO PUT DOWN", taken.kind.name()));
    }
    /// Let go of it, gently.
    pub fn put_down(&mut self) {
        let Some(mut bit) = self.held.take() else { return };
        let taken = bit;
        // On whatever is in front of the player, or else at the feet.
        let (e, d) = (self.eye(), self.dir());
        let w = self.scene();
        let far = (wall(&w, e, d) - 0.12).clamp(0., 1.1);
        bit.p = e + d * far;
        let (half, _) = bit.kind.size();
        // Set it on its feet, unless there is only air below.
        let down = below(&w, bit.p, 2.6);
        bit.still = down < 2.6;
        if bit.still {
            bit.p.1 += half - down;
            self.sounds.push(if bit.kind == Junk::Can { Cue::Can(bit.p, 0.) } else { Cue::Clink(bit.p) });
        }
        bit.v = O;
        bit.up = Y;
        bit.spin = O;
        bit.from = None;
        self.poise.hand.sets_down(&taken, bit.p);
        self.bits.push(bit);
    }
    /// How it would leave the hand: where, and how fast.
    pub fn lob(&self) -> (V, V) {
        let d = self.shot();
        // A little upwards, the way an arm throws. Not when aiming at the ground.
        let lift = 1.6 * (1. - d.1.abs());
        (self.eye() + d * 0.25, d * THROW + Y * lift + self.b.v * 0.5)
    }
    /// Throw what is in the hand.
    pub fn toss(&mut self) {
        let Some(mut bit) = self.held.take() else { return };
        self.poise.hand.lets_fly(&bit);
        let (p, v) = self.lob();
        let d = v.unit();
        bit.p = p;
        bit.v = v;
        bit.up = (Y + d * 0.3).unit();
        // End over end, the way it was thrown.
        bit.spin = cross(Y, d).unit() * 13.;
        bit.still = false;
        bit.from = Some(self.b.p);
        self.bits.push(bit);
        self.cool = 0.35;
        // The arm throws the way it cuts from above.
        self.cut_as(cuts::Stroke::Over);
        self.poise.tossed = 0.;
        self.block = false;
        self.sounds.push(Cue::Whoosh);
    }

    /// Advance everything that is still moving.
    pub fn clatter(&mut self, dt: f32, scene: &[Block]) {
        let mut bits = std::mem::take(&mut self.bits);
        let n = bits.len() as u32;
        let mut i = 0;
        while i < bits.len() {
            let b = &mut bits[i];
            // Now and then look whether the ground is still there: a crate may have
            // been pushed away, a lift may have left.
            if b.still && (self.beat + i as u32 * 5).is_multiple_of(48) && (b.p - self.b.p).len() < 45. {
                let gap = below(scene, b.p, 9.) - b.low();
                b.still = gap.abs() < 0.03;
            }
            if b.still || self.tumble(b, dt, scene, i as u32 * 31 + n) {
                i += 1;
            } else {
                bits.swap_remove(i);
            }
        }
        // Falling glass may have pushed new ones. Keep both.
        bits.append(&mut self.bits);
        self.bits = bits;
    }

    /// One step of one of them. Returns false when nothing is left of it.
    fn tumble(&mut self, b: &mut Bit, dt: f32, scene: &[Block], seed: u32) -> bool {
        b.v.1 -= DROP * dt;
        let (d, step) = (b.v.unit(), b.v.len() * dt);
        b.up = (b.up + cross(b.spin, b.up) * dt).unit();
        // People in the way.
        let who = (0..self.guards.len()).find(|&i| {
            let g = &self.guards[i];
            b.from.is_some() && g.up() && bounds(g.b.p, g.size()).ray(b.p, d) < step
        });
        if let Some(i) = who {
            self.bonk(i, b);
            if b.kind == Junk::Bottle {
                self.burst(b.p, b.lit > 0.);
                return false;
            }
            b.v = b.v * -0.2 + Y;
            b.from = None;
            return true;
        }
        let body = b.low();
        let near = scene
            .iter()
            .map(|s| (s.ray(b.p, d), s))
            .filter(|(t, _)| *t < step + body)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((t, hit)) = near else {
            b.p = b.p + d * step;
            // Into the water, or off the edge of the world.
            if b.v.1 < -0.5 && self.pool_at(b.p).is_some() {
                self.sounds.push(Cue::Splash(b.p));
                self.noise.push((b.p, 4.));
                b.v = O;
                b.still = true;
                b.from = None;
            }
            return b.p.1 > UNDER - 12.;
        };
        let at = b.p + d * t;
        let normal = face_of(hit, at);
        let blow = -b.v.dot(normal);
        // Things high up that do not like being hit.
        if b.from.take().is_some() {
            self.crack_lamp(at);
            self.jolt(at, 0.45);
            for c in &mut self.cams {
                if (c.p - at).len() < 0.45 && !c.dead {
                    // It hangs its head for a while, then finds its way back.
                    c.off = c.off.max(9.);
                    c.mine = 0.;
                    self.sounds.push(Cue::Spark(c.p));
                }
            }
        }
        if b.kind == Junk::Bottle && blow > BURST {
            self.burst(at + normal * 0.05, b.lit > 0.);
            return false;
        }
        b.p = at + normal * (body + 0.002);
        // Bounce off, and lose speed along the surface to friction.
        let along = b.v + normal * blow;
        let grip = if blow > 0.6 { 0.35 } else { 0.10 } * blow * 1.4;
        let along = along - along.unit() * grip.min(along.len());
        let bounce = if b.kind == Junk::Can { 0.42 } else { 0.25 };
        b.v = along + normal * if blow > 0.5 { blow * bounce } else { 0. };
        if blow > 0.9 {
            let loud = (blow / 12.).min(1.);
            self.sounds.push(if b.kind == Junk::Can { Cue::Can(b.p, loud) } else { Cue::Clink(b.p) });
            self.noise.push((b.p, 2. + (CAN_NOISE - 2.) * loud.sqrt()));
            let r = |i: u32| chance(seed + self.beat + i) * 2. - 1.;
            b.spin = V(r(0), r(1), r(2)) * (2. + blow);
        }
        if normal.1 > 0.5 && blow < 0.9 {
            // Rolling: it lies on its side, unless it was put down standing.
            if b.up.1 > 0.97 && along.len() < 0.8 {
                b.up = Y;
                b.v = b.v * 0.8;
            } else {
                let flat = b.up.flat();
                let side = if along.len() > 0.3 { cross(Y, along).unit() } else { flat.unit() };
                let side = side * if side.dot(flat) < 0. { -1. } else { 1. };
                b.up = (b.up + (side - b.up) * (12. * dt).min(1.)).unit();
            }
            b.spin = O;
            if b.v.len() < 0.12 && (b.up.1 > 0.97 || b.up.1.abs() < 0.03) {
                b.v = O;
                b.still = true;
                b.p.1 = at.1 + b.low();
            }
        }
        true
    }

    /// Glass everywhere. If it was lit, what was inside burns where it lands.
    pub fn burst(&mut self, p: V, lit: bool) {
        let drop = below(&self.w, p + Y * 0.1, 3.);
        if lit && drop < 3. {
            self.spill(p + Y * (0.1 - drop), 0.8, 8.);
        }
        for k in 0..26u32 {
            let r = |j: u32| chance(self.beat + k * 5 + j) * 2. - 1.;
            let v = V(r(0) * 3.2, r(1) * 2. + 1.4, r(2) * 3.2);
            self.fx.push((p, v, 0.45 + 0.2 * r(3), if k % 3 == 0 { 0x9fd8c0 } else { 0x4f8f78 }));
        }
        self.sounds.push(Cue::Smash(p));
        self.noise.push((p, SMASH_NOISE));
    }

    /// Somebody has been hit by a bottle or a can. It does no harm, but it hurts.
    fn bonk(&mut self, i: usize, b: &Bit) {
        let from = b.from.unwrap_or(b.p);
        self.sounds.push(if b.kind == Junk::Can { Cue::Can(b.p, 0.6) } else { Cue::Clink(b.p) });
        self.noise.push((b.p, 5.));
        let g = &self.guards[i];
        if g.machine() || g.turned > 0. || g.freed {
            return;
        }
        if g.dormant {
            return self.rouse(i);
        }
        if !g.hostile() {
            return self.panic(i, from);
        }
        // Heavy armour does not even flinch.
        if !matches!(g.role, Role::Enforcer | Role::Warden | Role::Protector | Role::Hunter) {
            let g = &mut self.guards[i];
            g.stun = g.stun.max(if b.kind == Junk::Bottle { 1.3 } else { 0.8 });
            g.motion.set(Act::Stagger);
            self.speak(i, Bark::Pain);
        }
        let g = &mut self.guards[i];
        g.focus = from + Y;
        g.attention = 4.;
        g.alert = g.alert.max(0.6);
        if g.mind != Mind::Combat {
            // They know which way it came from, not who threw it.
            self.think(i, Mind::Investigate);
            self.guards[i].known = from;
        }
    }

    /// Impulse, or an explosion: `kick` gives the push at a place.
    pub fn sweep_up(&mut self, kick: impl Fn(V) -> V) {
        let seed = self.beat;
        for (i, b) in self.bits.iter_mut().enumerate() {
            b.shove(kick(b.p - Y * 0.8) * 0.8, seed + i as u32 * 3);
        }
    }

    /// The launcher bursts bottles and makes cans jump. `reach` is how far the
    /// bolt got.
    pub fn plink(&mut self, e: V, d: V, reach: f32) {
        let hit = |b: &Bit| {
            let v = b.p - e;
            let far = v.dot(d);
            far > 0. && far < reach + 0.1 && (v - d * far).len() < 0.09
        };
        let Some(i) = self.bits.iter().position(hit) else { return };
        if self.bits[i].kind == Junk::Bottle {
            let b = self.bits.swap_remove(i);
            self.burst(b.p, b.lit > 0.);
        } else {
            let seed = self.beat;
            let p = self.bits[i].p;
            self.bits[i].shove(d * 7. + Y * 3., seed);
            self.sounds.push(Cue::Can(p, 0.8));
            self.noise.push((p, CAN_NOISE));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;

    fn start() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.bits.clear();
        g
    }
    fn run(g: &mut Game, seconds: f32) {
        for _ in 0..(seconds / DT) as usize {
            g.tick(DT, &[0; 512]);
        }
    }
    fn hand(g: &mut Game, kind: Junk) {
        g.held = Some(Bit { kind, label: 0, p: O, v: O, up: Y, spin: O, still: true, from: None, lit: 0. });
    }

    /// Every one of them lies on something, in plain sight, clear of other things.
    #[test]
    fn they_lie_where_they_should() {
        let l = level();
        let mut wrong = Vec::new();
        for b in &lay_out(l) {
            let bottom = b.p - Y * (b.low() - 0.005);
            if below(&l.w, bottom + Y * 0.02, 0.1) > 0.05 {
                wrong.push(format!("{:?} at {:?} floats", b.kind, b.p));
            }
            let me = Block { p: b.p + Y * 0.01, h: V(0.03, b.low() - 0.012, 0.03), kind: Kind::Body };
            if l.w.iter().any(|s| s.overlaps(me)) {
                wrong.push(format!("{:?} at {:?} is inside something", b.kind, b.p));
            }
            for t in &l.things {
                let rug = t.item.size().1 < 0.06;
                // Between the things of a full desk there is room for a can.
                if !rug && !t.item.set() && !t.item.solid() && t.bounds().overlaps(me) {
                    wrong.push(format!("{:?} at {:?} is inside a {:?}", b.kind, b.p, t.item));
                }
            }
            for i in &l.loot {
                if (i.p - b.p).len() < 0.2 {
                    wrong.push(format!("{:?} at {:?} is on top of {:?}", b.kind, b.p, i.item));
                }
            }
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    #[test]
    fn left_alone_they_stay_where_they_are() {
        let mut g = Game::new();
        g.menu = false;
        let before = g.bits.clone();
        run(&mut g, 2.);
        for (a, b) in before.iter().zip(&g.bits) {
            assert!(a == b, "{a:?} became {b:?}");
        }
    }

    #[test]
    fn a_can_is_taken_thrown_and_comes_to_rest() {
        let mut g = start();
        let mut can = lay_out(level()).into_iter().find(|b| b.kind == Junk::Can).unwrap();
        can.p = g.b.p + g.dir().flat().unit() * 0.8 + Y * 0.033;
        can.up = X;
        g.bits.push(can);
        g.pitch = -0.9;
        g.interact();
        assert!(g.held.is_some() && g.bits.is_empty(), "the hand reaches it");
        g.pitch = 0.1;
        g.attack(true);
        assert!(g.held.is_none() && g.bits.len() == 1);
        assert_eq!(g.menace, 0., "throwing a can is not an attack");
        let mut heard = 0;
        for _ in 0..900 {
            g.tick(DT, &[0; 512]);
            heard += g.sounds.iter().filter(|c| matches!(c, Cue::Can(..))).count();
            g.sounds.clear();
        }
        let b = g.bits[0];
        assert!(b.still, "{b:?}");
        assert!(heard >= 2, "it clatters ({heard})");
        assert!((b.p - g.b.p).len() > 6., "{:?}", b.p);
        assert!(b.up.1.abs() < 0.05 || b.up.1 > 0.95, "it lies down {:?}", b.up);
    }

    #[test]
    fn a_bottle_bursts_and_can_be_put_down_whole() {
        let mut g = start();
        hand(&mut g, Junk::Bottle);
        g.pitch = -0.6;
        g.interact();
        assert!(g.held.is_none());
        run(&mut g, 3.);
        assert_eq!(g.bits.len(), 1, "putting it down does not break it");
        assert!(g.bits[0].still && g.bits[0].up.1 > 0.97, "{:?}", g.bits[0]);
        hand(&mut g, Junk::Bottle);
        g.bits.clear();
        g.pitch = 0.;
        g.attack(false);
        run(&mut g, 3.);
        assert!(g.bits.is_empty(), "{:?}", g.bits);
    }

    #[test]
    fn a_guard_comes_to_look_where_it_broke() {
        let mut g = Game::new();
        g.menu = false;
        g.bits.clear();
        // A guard on the forecourt with his back to the player.
        let i = g.guards.iter().position(|p| p.hostile() && !p.machine() && p.b.p.1 < 0.5 && p.b.p.1 > -1. && !p.boss).unwrap();
        g.guards.swap(i, 1);
        g.guards.truncate(2);
        let at = g.guards[1].b.p + V(5., 0.2, 0.);
        g.b.p = V(60., 40., 60.);
        g.burst(at, false);
        run(&mut g, 0.1);
        assert!(g.guards[1].mind != Mind::Routine, "{:?}", g.guards[1].mind);
        assert!((g.guards[1].focus - at).len() < 0.5);
    }

    #[test]
    fn a_hit_staggers_and_turns_the_guard() {
        let mut g = start();
        let mut guard = Game::new().guards.into_iter().find(|p| p.role == Role::Guard).unwrap();
        let d = g.dir().flat().unit();
        guard.b.p = g.b.p + d * 6.;
        guard.face = d;
        g.guards.push(guard);
        hand(&mut g, Junk::Bottle);
        g.pitch = 0.;
        g.attack(true);
        run(&mut g, 0.6);
        let p = &g.guards[1];
        assert!(p.stun > 0., "stunned for {}", p.stun);
        assert_eq!(p.mind, Mind::Investigate);
        assert!((p.known - g.b.p).len() < 1.);
        assert!(p.up() && g.tally.kills == 0);
    }

    #[test]
    fn a_lamp_goes_out_and_a_bolt_bursts_a_bottle() {
        let mut g = start();
        let k = level().lamps.iter().position(|l| l.p.1 < 3.6 && l.p.1 > 2.8 && l.p.0 < -17.).unwrap();
        let mut bit = Bit { kind: Junk::Can, label: 0, p: level().lamps[k].p, v: X, up: Y, spin: O, still: false, from: Some(O), lit: 0. };
        g.crack_lamp(bit.p);
        assert!(g.dark[k]);
        bit.kind = Junk::Bottle;
        bit.p = g.eye() + g.dir() * 5.;
        bit.still = true;
        g.bits.push(bit);
        g.attack(false);
        assert!(g.bits.is_empty());
        assert!(g.noise.iter().any(|n| n.1 == SMASH_NOISE));
    }
}

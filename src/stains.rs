//! Blood, and where it ends up.
//!
//! Whoever is cut or shot leaves something behind. The drops fly on in the direction of
//! the blow: onto the wall behind them, or in an arc onto the floor. Those who do not get
//! up again lie in a dark pool that grows for half a minute. Under a roof all of it stays
//! for the rest of the night and dries. Rain and sprinklers wash it away.
//!
//! It is not a rule of the game: nobody looks at a stain or is alarmed by one. It is there
//! to be seen. A night without killing leaves a clean tower behind. splatter.rs draws it,
//! and BLOOD in the options switches the drawing off.
use super::*;
use crate::combat::face_of;
use crate::motion::Act;

/// How many stains are remembered. The oldest one goes first.
const MOST: usize = 48;
/// How far drops fly before they come down, in metres.
const REACH: f32 = 2.5;
/// Seconds a pool keeps growing.
const FLOW: f32 = 30.;
/// Seconds a body needs to come to rest before anything shows under it.
const FALL: f32 = 1.3;
/// Seconds the drops of one hit are in the air.
pub const FLIGHT: f32 = 0.8;

data! {
    enum Spill {
        /// Under a body.
        Pool,
        /// Thrown against a wall, from where it runs down.
        Wall,
        /// Drops on the floor, drawn out in the direction they flew.
        Floor,
    }
}
data! {
    /// One patch of blood.
    #[derive(Copy, Debug)]
    struct Stain {
        kind: Spill,
        /// Its middle on the surface, and which way that surface looks.
        p: V,
        n: V,
        /// Direction the drops flew.
        way: V,
        /// Half its width when it is finished, in metres.
        size: f32,
        /// How far the surface goes on from the middle: left, down, right, up (`axes`).
        edge: [f32; 4],
        /// Seconds it has been there. Below zero it is still on its way.
        age: f32,
        /// What water has left of it, 1..0, and whether rain falls on it.
        left: f32,
        rain: bool,
        /// Makes every one look different, 0..1.
        luck: f32,
        /// The body it still comes from.
        from: Option<usize>,
    }
}
data! {
    /// The drops of one hit in the air.
    #[derive(Copy, Debug)]
    struct Spurt {
        p: V,
        way: V,
        /// The blade throws some of it to the side as well. Nothing for a bolt.
        arc: V,
        /// 1 for a deadly wound, less for a graze.
        much: f32,
        /// Distance to whatever stops them.
        far: f32,
        age: f32,
        luck: f32,
    }
}

/// The two directions of a surface: to the right and up for somebody who looks at it.
pub fn axes(n: V) -> (V, V) {
    if n.1.abs() > 0.5 { (X, Z * -1.) } else { (V(n.2, 0., -n.0), Y) }
}

impl Stain {
    /// How far it has spread, 0..1. Fast at first.
    pub fn grown(&self) -> f32 {
        let long = match self.kind {
            Spill::Pool => FLOW,
            Spill::Wall => 3.5,
            Spill::Floor => 0.08,
        };
        (self.age / long).clamp(0., 1.).powf(0.6)
    }
    /// How dry it is, 0..1.
    pub fn dry(&self) -> f32 {
        ((self.age - 45.) / 240.).clamp(0., 1.)
    }
}

/// Where the chest of somebody who has fallen lies, seen from their feet.
pub fn chest(g: &Guard) -> V {
    // The same people fall on their backs as in actor.rs.
    let back = match g.motion.supine {
        0 => matches!(g.look, Look::Voss | Look::Enforcer | Look::Scientist(_)),
        k => k > 0,
    };
    g.face.flat().unit() * if back { -0.46 } else { 0.46 }
}

impl Game {
    /// Somebody was cut or shot. `push` is the direction of the blow, or nothing if the
    /// blade came from above. `cut` for a blade, `dead` if they will not get up again.
    pub fn bleed(&mut self, i: usize, push: V, cut: bool, dead: bool) {
        let g = &self.guards[i];
        let lying = g.motion.act == Act::Fall;
        let from = g.b.p + Y * if lying { 0.2 } else { 1.32 };
        let luck = chance(self.beat.wrapping_mul(97).wrapping_add(i as u32));
        let way = push.flat();
        if way.len() > 0.1 && !lying {
            let (way, much) = (way.unit(), if dead { 1. } else { 0.4 });
            let far = wall(&self.w, from, way);
            let turn = if luck > 0.5 { 1. } else { -1. };
            let arc = if cut { V(-way.2, 0., way.0) * turn } else { O };
            self.spurts.push(Spurt { p: from, way, arc, much, far, age: 0., luck });
            self.splash(from, way, dead, luck);
        }
        if dead {
            let still = Stain {
                kind: Spill::Pool,
                p: from,
                n: Y,
                way: O,
                size: 0.72 + 0.18 * luck,
                edge: [0.; 4],
                age: if lying { 0. } else { -FALL },
                left: 1.,
                rain: false,
                luck,
                from: Some(i),
            };
            self.keep(still);
        }
    }
    /// The drops of one hit land.
    fn splash(&mut self, from: V, way: V, dead: bool, luck: f32) {
        let side = V(-way.2, 0., way.0);
        // To the side, upwards, and half the width of what they leave.
        let drops: &[(f32, f32, f32)] = if dead {
            &[(0.04, 0.03, 0.78), (-0.45, 0.20, 0.40), (0.52, -0.16, 0.36)]
        } else {
            &[(0.10, -0.05, 0.30)]
        };
        for (k, &(turn, rise, size)) in drops.iter().enumerate() {
            let r = |j: u32| chance((luck * 65535.) as u32 + k as u32 * 31 + j);
            let d = (way + side * (turn + 0.3 * (r(0) - 0.5)) + Y * (rise + 0.2 * (r(1) - 0.5))).unit();
            let far = wall(&self.w, from, d);
            if far < REACH {
                // The further they fly, the wider they spread.
                self.stain(Spill::Wall, from + d * far, d, size * (0.6 + 0.4 * far / REACH), -far / 9., luck + k as f32 * 0.31);
                continue;
            }
            let out = from + d.flat().unit() * (0.9 + 1.1 * r(2));
            let down = below(&self.w, out, 3.);
            if down < 3. {
                self.stain(Spill::Floor, out - Y * down, d.flat().unit() - Y, size * 0.8, -0.4, luck + k as f32 * 0.31);
            }
        }
    }
    /// Put a stain where drops that flew along `d` have hit something at `p`.
    fn stain(&mut self, kind: Spill, p: V, d: V, size: f32, age: f32, luck: f32) {
        let Some((n, edge)) = self.canvas(p, d, size) else { return };
        let rain = self.drenched(p + n * 0.05);
        self.keep(Stain { kind, p, n, way: d - n * d.dot(n), size, edge, age, left: 1., rain, luck: luck.fract(), from: None });
    }
    /// Which way the surface at `p` looks, and how far it goes on to all four sides.
    /// Nothing for things that move or break: a stain would stay behind in the air.
    fn canvas(&self, p: V, d: V, size: f32) -> Option<(V, [f32; 4])> {
        let at = self.w.iter().position(|b| b.holds(p + d.unit() * 0.01))?;
        let moves = self.doors.iter().any(|q| q.block == at) || self.lifts.iter().any(|q| q.block == at) || self.slings.iter().any(|q| q.block == at);
        if moves || matches!(self.w[at].kind, Kind::Glass | Kind::Vent | Kind::Rail) {
            return None;
        }
        let n = face_of(&self.w[at], p);
        let close = near(&self.w, p - Y * size, V(size, size, size), 0.2);
        let solid = |q: V| close.iter().any(|b| b.holds(q));
        let (right, up) = axes(n);
        let edge = [right * -1., up * -1., right, up].map(|way| {
            const STEP: f32 = 0.04;
            let mut far = 0.;
            while far < size {
                let q = p + way * (far + STEP);
                // Over the edge, or against something that stands on it.
                if !solid(q - n * 0.02) || solid(q + n * 0.02) {
                    break;
                }
                far += STEP;
            }
            far.min(size)
        });
        Some((n, edge))
    }
    fn keep(&mut self, stain: Stain) {
        if self.stains.len() >= MOST {
            self.stains.remove(0);
        }
        self.stains.push(stain);
    }
    /// Everything about blood that has to happen each tick.
    pub fn seep(&mut self, dt: f32) {
        self.spurts.iter_mut().for_each(|s| s.age += dt);
        self.spurts.retain(|s| s.age < FLIGHT);
        for k in 0..self.stains.len() {
            let mut s = self.stains[k];
            let was = s.age;
            s.age += dt;
            if let Some(i) = s.from {
                let g = &self.guards[i];
                let (at, still) = (g.b.p + chest(g), g.b.ground && g.b.v.len() < 0.3);
                let carried = self.carry == Some(i) || g.hp > 0;
                if was < 0. {
                    if carried {
                        // Picked up before anything could be seen.
                        s.left = 0.;
                    } else if s.age >= 0. {
                        // It shows as soon as they lie still.
                        s.age = -0.001;
                        if still {
                            let down = below(&self.w, at + Y * 0.3, 0.8);
                            let p = at + Y * (0.3 - down);
                            match self.canvas(p, Y * -1., s.size).filter(|_| down < 0.8) {
                                Some((n, edge)) => (s.p, s.n, s.edge, s.age, s.rain) = (p, n, edge, 0., self.drenched(p + Y * 0.05)),
                                None => s.left = 0.,
                            }
                        }
                    }
                } else if carried || (at - s.p).flat().len() > 0.5 {
                    // Whoever is carried away leaves behind what there is.
                    s.size *= s.grown();
                    s.age = s.age.max(FLOW);
                    s.from = None;
                }
            }
            if s.age > 0. && (s.rain || k == self.beat as usize % MOST && self.showered(s.p)) {
                // Tested in turns, so that counts for all of them.
                s.left -= if s.rain { dt / 50. } else { dt * MOST as f32 / 25. };
            }
            self.stains[k] = s;
        }
        self.stains.retain(|s| s.left > 0.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A guard on a floor, with a wall this far behind them.
    fn room(behind: f32) -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.w = vec![
            Block::new(V(0., -0.5, 0.), V(30., 0.5, 30.)),
            Block::new(V(0., 2., -behind - 0.2), V(30., 2., 0.2)),
            // A roof, or the rain would wash it all away.
            Block::new(V(0., 6., 0.), V(30., 0.2, 30.)),
        ];
        g.boxes.clear();
        g.doors.clear();
        g.lifts.clear();
        g.slings.clear();
        g.guards.truncate(1);
        g.guards[0].b = body(O);
        g.guards[0].face = Z;
        g.b = body(V(0., 0., 1.4));
        g
    }
    fn wait(g: &mut Game, seconds: f32) {
        for _ in 0..(seconds * 120.) as usize {
            g.tick(1. / 120., &[0; 512]);
        }
    }
    #[test]
    fn drops_land_on_the_wall_behind_and_run_down() {
        let mut g = room(1.);
        g.strike(0, 99, Z * -4. + Y * 2., true);
        let splash = g.stains.iter().find(|s| s.kind == Spill::Wall).expect("nothing on the wall");
        assert!((splash.p.2 + 1.).abs() < 0.01 && splash.n == Z && splash.p.1 > 0.6);
        assert!(splash.edge.iter().all(|e| *e > 0.3), "{:?}", splash.edge);
        assert!(!g.spurts.is_empty());
        wait(&mut g, 2.);
        assert!(g.spurts.is_empty());
    }
    #[test]
    fn without_a_wall_they_land_on_the_floor() {
        let mut g = room(9.);
        g.strike(0, 99, Z * -4. + Y * 2., true);
        let drops: Vec<_> = g.stains.iter().filter(|s| s.kind == Spill::Floor).collect();
        assert_eq!(drops.len(), 3);
        assert!(drops.iter().all(|s| s.p.1.abs() < 0.01 && s.n == Y && s.p.2 < -0.5));
    }
    #[test]
    fn the_dead_lie_in_a_pool_that_grows_and_stays_when_they_are_carried_off() {
        let mut g = room(9.);
        g.strike(0, 99, Z * -4. + Y * 2., true);
        wait(&mut g, 8.);
        let pool = |g: &Game| *g.stains.iter().find(|s| s.kind == Spill::Pool).expect("no pool");
        let early = pool(&g);
        assert!((early.p - g.guards[0].b.p).flat().len() < 0.6 && early.p.1.abs() < 0.01);
        assert!(early.age > 0. && early.grown() < 0.6);
        wait(&mut g, 8.);
        assert!(pool(&g).grown() > early.grown() + 0.1);
        let wide = pool(&g).size * pool(&g).grown();
        g.guards[0].b.p.0 += 4.;
        wait(&mut g, 1.);
        let end = pool(&g);
        assert!(end.from.is_none() && (end.size * end.grown() - wide).abs() < 0.03);
    }
    #[test]
    fn sleepers_machines_and_fire_leave_nothing_behind() {
        let mut g = room(1.);
        g.subdue(0);
        wait(&mut g, 2.);
        g.guards[0].sleep = false;
        g.strike(0, 99, O, false);
        assert!(g.stains.is_empty() && g.spurts.is_empty());
        let mut g = room(1.);
        g.guards[0].role = Role::Drone;
        g.strike(0, 99, Z * -4., true);
        assert!(g.stains.is_empty());
    }
    #[test]
    fn rain_washes_it_away_and_old_ones_make_room() {
        let mut g = room(9.);
        g.strike(0, 99, Z * -4. + Y * 2., true);
        for s in &mut g.stains {
            (s.rain, s.from, s.age) = (true, None, 1.);
        }
        for _ in 0..60 * 30 {
            g.seep(1. / 30.);
        }
        assert!(g.stains.is_empty());
        for k in 0..200 {
            g.stain(Spill::Floor, V(k as f32 * 0.1 - 10., 0., 3.), Y * -1., 0.3, 0., 0.5);
        }
        assert_eq!(g.stains.len(), MOST);
        assert!((g.stains[MOST - 1].p.0 - 9.9).abs() < 0.01);
    }
}

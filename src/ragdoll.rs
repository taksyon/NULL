//! A person without any strength left: sixteen joints that fall, swing and drag along
//! after each other.
//!
//! Nothing in here is an animation. Every joint is a small ball with a speed. In each
//! step all of them fall a little, and then they are pulled back until every bone has
//! its length again, no knee bends the wrong way and nothing is inside a wall. Doing
//! that a few times per step is enough, and it makes arms and legs follow the trunk
//! late and loosely, bodies fold over railings and lie on stairs the way they landed.
//!
//! This file only knows joints and boxes. Who is thrown, and what happens to whoever is
//! in the way, is in heave.rs. How the joints become a drawn person is in droop.rs.
use super::*;

/// Number of joints, and which is which. Left and right as the person themselves would
/// say, and always next to each other.
pub const JOINTS: usize = 16;
pub const HIP: usize = 0;
pub const WAIST: usize = 2;
pub const SHOULDER: usize = 3;
pub const HEAD: usize = 5;
pub const ELBOW: usize = 6;
pub const HAND: usize = 8;
pub const KNEE: usize = 10;
pub const ANKLE: usize = 12;
pub const TOE: usize = 14;

/// How thick the body is around each joint.
const THICK: [f32; JOINTS] =
    [0.13, 0.13, 0.13, 0.12, 0.12, 0.115, 0.06, 0.06, 0.045, 0.045, 0.08, 0.08, 0.07, 0.07, 0.045, 0.045];
/// How easily each joint is moved by its neighbours: the trunk is heavy, hands are not.
const LIGHT: [f32; JOINTS] = [0.5, 0.5, 0.4, 0.5, 0.5, 0.7, 1.2, 1.2, 1.6, 1.6, 0.9, 0.9, 1.2, 1.2, 1.8, 1.8];

/// Two joints, and the shortest and longest way between them in metres.
type Tie = (usize, usize, f32, f32);
/// Bones, which never change their length.
const BONES: [Tie; 17] = [
    (0, 1, 0.169, 0.169),
    (0, 2, 0.262, 0.262),
    (1, 2, 0.262, 0.262),
    (3, 4, 0.402, 0.402),
    (3, 2, 0.324, 0.324),
    (4, 2, 0.324, 0.324),
    (5, 3, 0.29, 0.33),
    (5, 4, 0.29, 0.33),
    (3, 6, 0.272, 0.272),
    (4, 7, 0.272, 0.272),
    (6, 8, 0.330, 0.330),
    (7, 9, 0.330, 0.330),
    (0, 10, 0.381, 0.381),
    (1, 11, 0.381, 0.381),
    (10, 12, 0.378, 0.378),
    (11, 13, 0.378, 0.378),
    // The two halves of the neck keep the head from sinking into the chest.
    (5, 2, 0.44, 0.52),
];
/// How far joints may bend, as distances between their neighbours, and what keeps limbs
/// from going through the trunk or each other.
const LIMITS: [Tie; 31] = [
    // Feet.
    (12, 14, 0.137, 0.137),
    (13, 15, 0.137, 0.137),
    (10, 14, 0.385, 0.495),
    (11, 15, 0.385, 0.495),
    // The back bends and twists a little.
    (0, 3, 0.40, 0.530),
    (1, 4, 0.40, 0.530),
    (0, 4, 0.47, 0.600),
    (1, 3, 0.47, 0.600),
    // Knees and elbows do not fold up completely.
    (0, 12, 0.34, 0.752),
    (1, 13, 0.34, 0.752),
    (3, 8, 0.26, 0.592),
    (4, 9, 0.26, 0.592),
    // Legs: together, apart, and up to the chest.
    (10, 11, 0.13, 0.62),
    (12, 13, 0.13, 1.00),
    (10, 13, 0.13, 9.),
    (11, 12, 0.13, 9.),
    (10, 2, 0.30, 9.),
    (11, 2, 0.30, 9.),
    (10, 1, 0.24, 9.),
    (11, 0, 0.24, 9.),
    // Arms next to the trunk, not in it.
    (6, 2, 0.24, 9.),
    (7, 2, 0.24, 9.),
    (6, 4, 0.30, 9.),
    (7, 3, 0.30, 9.),
    (8, 2, 0.19, 9.),
    (9, 2, 0.19, 9.),
    (8, 0, 0.17, 9.),
    (9, 1, 0.17, 9.),
    (8, 5, 0.16, 9.),
    (9, 5, 0.16, 9.),
    (8, 9, 0.10, 9.),
];
/// Sinews. Even without any strength knees, hips, elbows and the back drift towards a
/// loose, nearly straight pose: two joints and the way between them when at ease.
const EASE: [(usize, usize, f32); 10] = [
    (0, 12, 0.715),
    (1, 13, 0.700),
    (3, 10, 0.86),
    (4, 11, 0.84),
    (3, 8, 0.54),
    (4, 9, 0.52),
    (0, 3, 0.515),
    (1, 4, 0.515),
    (10, 14, 0.46),
    (11, 15, 0.46),
];
/// The share of that way they go per step.
const SINEW: f32 = 0.010;
/// Bones whose middle must not go through things either: a railing would fit between
/// their ends.
const SHAFTS: [(usize, usize); 10] =
    [(0, 10), (1, 11), (10, 12), (11, 13), (3, 6), (4, 7), (6, 8), (7, 9), (0, 3), (1, 4)];

/// Pull downwards on a limp body, in m/s². Less than for people who jump, or nobody
/// could be thrown farther than two steps.
pub const PULL: f32 = 14.;
/// How often everything is pulled back into shape per step.
const ROUNDS: usize = 9;
/// Slower than this counts as lying still, in m/s.
const CALM: f32 = 0.22;

/// Standing upright, facing +Z with the left side at +X, feet at the origin.
const STANDING: [V; JOINTS] = [
    V(0.084, 0.856, 0.),
    V(-0.084, 0.856, 0.),
    V(0., 1.104, -0.008),
    V(0.20, 1.359, -0.020),
    V(-0.20, 1.359, -0.020),
    V(0., 1.598, 0.010),
    V(0.27, 1.105, 0.045),
    V(-0.27, 1.105, 0.045),
    V(0.23, 0.835, 0.23),
    V(-0.23, 0.835, 0.23),
    V(0.103, 0.476, 0.02),
    V(-0.103, 0.476, 0.02),
    V(0.115, 0.098, -0.01),
    V(-0.115, 0.098, -0.01),
    V(0.145, 0.02, 0.10),
    V(-0.145, 0.02, 0.10),
];
/// Over the left shoulder of somebody who stands at the origin and faces +Z: the legs
/// hang down in front, head and arms behind. Measured from the clip "slung".
const SLUNG: [V; JOINTS] = [
    V(0.099, 1.487, 0.016),
    V(0.268, 1.490, 0.022),
    V(0.193, 1.374, -0.205),
    V(-0.006, 1.365, -0.449),
    V(0.389, 1.389, -0.455),
    V(0.190, 1.340, -0.695),
    V(0.006, 1.093, -0.432),
    V(0.370, 1.117, -0.436),
    V(0.037, 0.765, -0.400),
    V(0.328, 0.790, -0.402),
    V(0.098, 1.265, 0.326),
    V(0.268, 1.265, 0.330),
    V(0.096, 0.887, 0.344),
    V(0.268, 0.887, 0.344),
    V(0.073, 0.816, 0.460),
    V(0.316, 0.823, 0.460),
];

pub fn cross(a: V, b: V) -> V {
    V(a.1 * b.2 - a.2 * b.1, a.2 * b.0 - a.0 * b.2, a.0 * b.1 - a.1 * b.0)
}
/// Turn a point from "facing +Z" to "facing `f`".
fn facing(q: V, f: V) -> V {
    V(q.0 * f.2 + q.2 * f.0, q.1, q.2 * f.2 - q.0 * f.0)
}

data! {
    /// All joints of one body: where they are, and how fast they move.
    #[derive(Copy, Debug)]
    struct Joints {
        p: [V; JOINTS],
        v: [V; JOINTS],
    }
}

/// The hardest blow against something solid during one step.
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    /// Which solid, where, and which way its surface looks.
    pub block: usize,
    pub at: V,
    pub normal: V,
    /// Metres per second straight into it.
    pub speed: f32,
}

impl Joints {
    /// Somebody standing with the feet at `p`, looking along `f`.
    pub fn standing(p: V, f: V) -> Self {
        Self { p: STANDING.map(|q| p + facing(q, f)), v: [O; JOINTS] }
    }
    /// Somebody hanging over the shoulder of a person at `p` who looks along `f`.
    pub fn slung(p: V, f: V) -> Self {
        Self { p: SLUNG.map(|q| p + facing(q, f)), v: [O; JOINTS] }
    }
    /// The middle between two joints that belong together.
    pub fn mid(&self, pair: usize) -> V {
        (self.p[pair] + self.p[pair + 1]) * 0.5
    }
    /// The middle of the trunk.
    pub fn core(&self) -> V {
        self.p[..5].iter().fold(O, |a, p| a + *p) * 0.2
    }
    /// How fast the trunk moves.
    pub fn speed(&self) -> V {
        self.v[..5].iter().fold(O, |a, p| a + *p) * 0.2
    }
    /// Which way the belly looks, and which way the chest does.
    pub fn fronts(&self) -> (V, V) {
        let hips = cross(self.p[HIP] - self.p[HIP + 1], self.p[WAIST] - self.mid(HIP)).unit();
        let chest = cross(self.p[SHOULDER] - self.p[SHOULDER + 1], self.mid(SHOULDER) - self.p[WAIST]).unit();
        (hips, chest)
    }
    /// The lowest point of the whole body.
    pub fn lowest(&self) -> f32 {
        self.p.iter().zip(THICK).map(|(p, r)| p.1 - r).fold(f32::MAX, f32::min)
    }
    /// Where the rules think this body is: on the floor below the hips. For somebody
    /// who still stands that is between the feet.
    pub fn place(&self) -> V {
        let hips = self.mid(HIP);
        let upright = ((self.mid(SHOULDER) - hips).unit().1 - 0.5) / 0.4;
        let lying = hips.1 - THICK[HIP];
        let t = upright.clamp(0., 1.);
        V(hips.0, lying + (self.lowest() - lying) * t, hips.2)
    }
    /// Move everything at once.
    pub fn shift(&mut self, by: V) {
        for p in &mut self.p {
            *p = *p + by;
        }
    }
    /// Push the whole body.
    pub fn push(&mut self, v: V) {
        for u in &mut self.v {
            *u = *u + v;
        }
    }
    /// Turn it around its middle. The length of `spin` is the speed in rad/s.
    pub fn spin(&mut self, spin: V) {
        let c = self.core();
        for (v, p) in self.v.iter_mut().zip(self.p) {
            *v = *v + cross(spin, p - c);
        }
    }
    /// Bring every joint to the same side of the walls as the point `from`, which has to
    /// be free. For somebody who is thrown while the back is against a wall.
    pub fn squeeze(&mut self, from: V, w: &[Block]) {
        for (p, r) in self.p.iter_mut().zip(THICK) {
            let to = *p - from;
            let far = to.len();
            let room = wall(w, from, to.unit()) - r;
            if room < far {
                *p = from + to.unit() * room.max(0.);
            }
        }
    }
    /// The box around the whole body.
    pub fn extent(&self) -> Block {
        let (mut a, mut b) = (self.p[0], self.p[0]);
        for p in self.p {
            a = V(a.0.min(p.0), a.1.min(p.1), a.2.min(p.2));
            b = V(b.0.max(p.0), b.1.max(p.1), b.2.max(p.2));
        }
        Block::new((a + b) * 0.5, (b - a) * 0.5 + V(1., 1., 1.) * 0.09)
    }
    /// The solids that matter for the next step.
    pub fn around(&self, w: &[Block]) -> Vec<(usize, Block)> {
        let fast = self.v.iter().map(|v| v.len()).fold(0., f32::max);
        let more = 0.16 + fast / 60.;
        let mut zone = self.extent();
        zone.h = zone.h + V(more, more, more);
        w.iter().copied().enumerate().filter(|(_, s)| s.overlaps(zone)).collect()
    }

    /// One step of `dt` seconds. `w` comes from [`Joints::around`]. Returns the hardest
    /// blow, if there was one, and how many joints touch something.
    pub fn step(&mut self, w: &[(usize, Block)], dt: f32) -> (Option<Blow>, usize) {
        let was = self.p;
        let mut before = self.v;
        for i in 0..JOINTS {
            // Air slows arms and legs down more than the trunk.
            before[i] = (before[i] - Y * (PULL * dt)) * (1. - 0.10 * LIGHT[i] * dt);
            before[i] = before[i] * (32. / before[i].len().max(32.));
            self.p[i] = self.p[i] + before[i] * dt;
        }
        // In slowed time sinews take their time as well.
        let sinew = SINEW * dt * 120.;
        for (a, b, at_ease) in EASE {
            let far = (self.p[b] - self.p[a]).len();
            self.pull((a, b, far + (at_ease - far) * sinew, far + (at_ease - far) * sinew));
        }
        let mut touch: [Option<(usize, V)>; JOINTS] = [None; JOINTS];
        for _ in 0..ROUNDS {
            for tie in BONES.iter().chain(&LIMITS) {
                self.pull(*tie);
            }
            self.bend();
            for (i, t) in touch.iter_mut().enumerate() {
                if let Some(hit) = clear_of(&mut self.p[i], was[i], THICK[i], w) {
                    *t = Some(hit);
                }
            }
            for (a, b) in SHAFTS {
                let mid = (self.p[a] + self.p[b]) * 0.5;
                let mut q = mid;
                let r = (THICK[a] + THICK[b]) * 0.4;
                clear_of(&mut q, (was[a] + was[b]) * 0.5, r, w);
                let by = q - mid;
                if by.len() > 1e-5 {
                    let by = by * (0.09 / by.len().max(0.09));
                    self.p[a] = self.p[a] + by;
                    self.p[b] = self.p[b] + by;
                }
            }
        }
        // Whatever the pulling did: no joint ever goes through something solid.
        for i in 0..JOINTS {
            let way = self.p[i] - was[i];
            let far = way.len();
            if far > 1e-6 && w.iter().any(|(_, s)| !s.holds(was[i]) && s.ray(was[i], way.unit()) < far) {
                self.p[i] = was[i];
            }
        }
        let mut blow: Option<Blow> = None;
        for i in 0..JOINTS {
            let mut v = (self.p[i] - was[i]) * (1. / dt);
            if let Some((block, n)) = touch[i] {
                let into = -before[i].dot(n);
                if into > blow.map_or(0.3, |b| b.speed) {
                    blow = Some(Blow { block, at: self.p[i] - n * THICK[i], normal: n, speed: into });
                }
                // Bounce a little, and rub along the surface.
                let out = v.dot(n);
                let along = v - n * out;
                let grip = 0.55 * PULL * dt + 0.16 * into.max(0.);
                let along = along - along.unit() * grip.min(along.len());
                let out = if into > 1.6 { out.max(into * 0.16) } else { out.min(0.2) };
                v = along + n * out;
            }
            self.v[i] = v * (34. / v.len().max(34.));
        }
        // Pulling a body back into shape never makes it faster than it was. What is too
        // much goes out of the flailing first, and out of the flight only if it must.
        let power = |v: &[V; JOINTS], less: V| {
            v.iter().zip(LIGHT).map(|(v, l)| (*v - less).dot(*v - less) / l).sum::<f32>()
        };
        let excess = power(&self.v, O) - power(&before, O);
        if excess > 0. {
            let heavy: f32 = LIGHT.iter().map(|l| 1. / l).sum();
            let mean = self.v.iter().zip(LIGHT).fold(O, |a, (v, l)| a + *v * (1. / l)) * (1. / heavy);
            let loose = power(&self.v, mean);
            let keep = (1. - excess / loose.max(1e-9)).max(0.).sqrt();
            let slow = 1. - ((excess - loose).max(0.) / power(&self.v, O).max(1e-9)).min(1.);
            for v in &mut self.v {
                *v = (mean + (*v - mean) * keep) * slow;
            }
        }
        // Flesh is not a spring: differences between neighbours die away.
        for (a, b, ..) in BONES {
            let d = (self.v[b] - self.v[a]) * (1.6 * dt).min(0.5);
            self.v[a] = self.v[a] + d;
            self.v[b] = self.v[b] - d;
        }
        (blow, touch.iter().filter(|t| t.is_some()).count())
    }
    /// Slow everything down, for a body that has nearly come to rest.
    pub fn soothe(&mut self, share: f32) {
        for v in &mut self.v {
            *v = *v * (1. - share.min(1.));
        }
    }
    pub fn calm(&self) -> bool {
        self.v.iter().zip(LIGHT).all(|(v, l)| v.len() < CALM * (0.6 + l))
    }
    /// Which way the floor falls off below, if it does so like a flight of stairs. The
    /// length says how steep, 1 is as steep as stairs get.
    pub fn downhill(&self, near: &[(usize, Block)]) -> Option<V> {
        let c = self.core() + Y * 0.1;
        // Only solids next to the body are known here, so look no deeper than that.
        let deep = |at: V| near.iter().map(|(_, s)| s.ray(at, Y * -1.)).fold(1.2, f32::min);
        let slope = |d: V| deep(c + d * 0.38) - deep(c - d * 0.38);
        let way = V(slope(X), 0., slope(Z)) * (1. / 0.5);
        // Beyond an edge there is no slope but a drop, and gravity knows about that.
        let steep = way.len();
        (0.4..1.9).contains(&steep).then(|| way * (1. / steep.max(1.)))
    }
    /// Has something solid moved into the trunk, like the floor of a lift?
    pub fn buried(&self, w: &[Block]) -> bool {
        w.iter().any(|s| self.p[..5].iter().any(|p| s.holds(*p)))
    }
    /// Is it held up by something? Used now and then for a body at rest.
    pub fn supported(&self, w: &[Block]) -> bool {
        let near = self.around(w);
        let on = |i: usize| {
            let feel = Block::new(self.p[i] - Y * 0.02, V(1., 1., 1.) * (THICK[i] + 0.015));
            near.iter().any(|(_, s)| s.overlaps(feel) && s.p.1 < self.p[i].1)
        };
        (0..5).filter(|i| on(*i)).count() >= 2 || on(KNEE) as u8 + on(KNEE + 1) as u8 + on(HEAD) as u8 + (0..5).any(on) as u8 >= 2
    }

    /// Bring all joints to where a body on a floor at height `floor` can have them, without
    /// any time passing. For poses that somebody has drawn: otherwise the first step does the
    /// same with a jerk.
    pub fn settle(&mut self, floor: f32) {
        for _ in 0..ROUNDS * 3 {
            for tie in BONES.iter().chain(&LIMITS) {
                self.pull(*tie);
            }
            self.bend();
            for (p, r) in self.p.iter_mut().zip(THICK) {
                p.1 = p.1.max(floor + r);
            }
        }
    }
    /// Bring two joints back to a possible distance.
    fn pull(&mut self, (a, b, short, long): Tie) {
        let d = self.p[b] - self.p[a];
        let far = d.len();
        let fix = far - far.clamp(short, long);
        if fix == 0. || far < 1e-5 {
            return;
        }
        let share = d * (fix / far / (LIGHT[a] + LIGHT[b]));
        self.p[a] = self.p[a] + share * LIGHT[a];
        self.p[b] = self.p[b] - share * LIGHT[b];
    }
    /// The directions in which a body does not bend.
    fn bend(&mut self) {
        let (belly, chest) = self.fronts();
        // Backwards the spine gives only a little.
        let line = (self.mid(HIP) + self.mid(SHOULDER)) * 0.5;
        let front = (belly + chest).unit();
        let arch = (self.p[WAIST] - line).dot(front) - 0.045;
        if arch > 0. {
            self.p[WAIST] = self.p[WAIST] - front * (arch * 0.5);
            for i in [HIP, HIP + 1, SHOULDER, SHOULDER + 1] {
                self.p[i] = self.p[i] + front * (arch * 0.25);
            }
        }
        // The head does not tip over backwards.
        let back = (self.mid(SHOULDER) - self.p[HEAD]).dot(chest) - 0.12;
        if back > 0. {
            self.p[HEAD] = self.p[HEAD] + chest * (back * 0.7);
            for i in [SHOULDER, SHOULDER + 1] {
                self.p[i] = self.p[i] - chest * (back * 0.15);
            }
        }
        let axis = (self.p[HIP] - self.p[HIP + 1]).unit();
        for side in 0..2 {
            let (hip, knee, ankle, toe) = (HIP + side, KNEE + side, ANKLE + side, TOE + side);
            // Thighs swing far to the front and hardly to the back.
            let thigh = self.p[knee] - self.p[hip];
            let behind = -thigh.dot(belly) - 0.13;
            if behind > 0. {
                self.p[knee] = self.p[knee] + belly * (behind * 0.7);
                self.p[hip] = self.p[hip] - belly * (behind * 0.3);
            }
            // The knee stays in front of the line from the hip to the ankle.
            let ahead = cross(self.p[ankle] - self.p[hip], axis).unit();
            let wrong = 0.012 - (self.p[knee] - self.p[hip]).dot(ahead);
            if wrong > 0. && wrong < 0.4 {
                self.p[knee] = self.p[knee] + ahead * (wrong * 0.5);
                self.p[hip] = self.p[hip] - ahead * (wrong * 0.2);
                self.p[ankle] = self.p[ankle] - ahead * (wrong * 0.3);
            }
            // And the foot points forwards from there.
            let shin = (self.p[ankle] - self.p[knee]).unit();
            let forth = cross(axis, shin).unit() * -1.;
            let wrong = 0.05 - (self.p[toe] - self.p[ankle]).dot(forth);
            if wrong > 0. {
                self.p[toe] = self.p[toe] + forth * wrong;
            }
            // Elbows do not meet behind the back.
            let (shoulder, elbow) = (SHOULDER + side, ELBOW + side);
            let behind = -(self.p[elbow] - self.p[shoulder]).dot(chest) - 0.17;
            if behind > 0. {
                self.p[elbow] = self.p[elbow] + chest * (behind * 0.8);
                self.p[shoulder] = self.p[shoulder] - chest * (behind * 0.2);
            }
        }
    }
}

/// Push a ball of radius `r` that came from `was` out of everything solid. Returns the
/// last thing it touched and which way its surface looks there.
fn clear_of(p: &mut V, was: V, r: f32, w: &[(usize, Block)]) -> Option<(usize, V)> {
    let mut out = None;
    for (i, s) in w {
        let d = *p - s.p;
        let gap = d.abs() - s.h;
        if gap.0 >= r || gap.1 >= r || gap.2 >= r {
            // Too fast to notice something thin?
            let way = *p - was;
            let far = way.len();
            if far < r || s.holds(was) || s.ray(was, way.unit()) >= far {
                continue;
            }
            let t = s.ray(was, way.unit());
            let n = s.face(was + way.unit() * t, way.unit());
            *p = was + way.unit() * t + n * r;
            out = Some((*i, n));
            continue;
        }
        if gap.0 <= 0. && gap.1 <= 0. && gap.2 <= 0. {
            // The middle is inside. Leave the way it came in, or else the shortest way.
            let way = *p - was;
            let n = if !s.holds(was) && way.len() > 1e-6 {
                s.face(was + way.unit() * s.ray(was, way.unit()), way.unit())
            } else if gap.1 >= gap.0.max(gap.2) - 0.02 {
                Y * d.1.signum()
            } else if gap.0 > gap.2 {
                X * d.0.signum()
            } else {
                Z * d.2.signum()
            };
            *p = *p + n * (s.h.dot(n.abs()) - d.dot(n) + r);
            out = Some((*i, n));
            continue;
        }
        let near = V(d.0.clamp(-s.h.0, s.h.0), d.1.clamp(-s.h.1, s.h.1), d.2.clamp(-s.h.2, s.h.2));
        let off = d - near;
        let far = off.len();
        if far < r && far > 1e-6 {
            let n = off * (1. / far);
            *p = *p + n * (r - far);
            out = Some((*i, n));
        }
    }
    out
}

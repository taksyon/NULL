//! The quiet end of a high fall: crash into somebody, roll over with them once, get up.
//!
//! SUBDUE in a fall is a blow beside the neck when it comes from low down (finisher.rs). From
//! [`HIGH`] metres on there is too much speed for that, and the player puts it into a roll:
//! shoulder and both arms first, down together, once over each other, then the limp body is
//! pushed away and the player comes up over one knee. That takes about twice as long as a
//! drop assassination, nothing can be done meanwhile, and everybody can see it. That is the
//! price of not killing.
//!
//! 1. [`Game::landing_strip`] looks for room before anything begins: a strip of level, empty,
//!    dry floor in some direction, long or short. If there is none, it is the blow after all.
//! 2. The scene is one of those in finisher.rs and uses its fall, its clocks and its end. This
//!    file has the way of the two bodies ([`Finish::pair`]), pushes the limp one along it
//!    ([`Game::roll_along`]) and leads the player's eyes ([`Game::tumbling`]).
//! 3. clinch.rs puts the hands on the victim, hero.rs lays the player's whole body down.
//!
//! The view really turns over with HEAD MOVEMENT at [`FULL`] or more. Below that the eyes stay
//! above the two bodies, dip and tilt. From outside the body rolls either way.
use super::*;
use crate::finisher::{Blow, Finish};
use crate::ragdoll::{cross, ANKLE, ELBOW, HAND, HEAD, HIP, KNEE, SHOULDER, WAIST};

/// How far the highest point of the fall has to be above the victim's feet. A jump goes up
/// 1.35 m, so from a table it is 2.1 m and from the roof of a car 2.8 m. The lowest walkways
/// are 3 m up, and a storey is 5 m.
pub const HIGH: f32 = 3.2;
/// How far the two roll, with enough room and with little.
const LONG: [f32; 2] = [1.5, 0.95];
/// The body lies across the way it rolls, but the player still wants to see where it goes:
/// so many radians between the direction of the fall and the bodies.
const ACROSS: f32 = 0.70;
/// By the clock of the scene: when the roll begins and ends, when the player begins to get up,
/// may stand up straight, and has everything back.
const TURN: (f32, f32) = (0.08, 1.0);
pub const RISE: f32 = 0.86;
pub const STAND: f32 = 1.10;
pub const END: f32 = 1.50;
/// Walking on a moment before the end is allowed. Earlier than that nothing is.
pub const CANCEL: f32 = 1.40;
/// So far round the hands let go and push, in parts of a full turn.
const PUSH: f32 = 0.64;
/// The neck of the lower one above the floor, and from there to the middle between the two.
const LOW: f32 = 0.14;
const HALF: f32 = 0.15;
/// From HEAD MOVEMENT 50 % on the view turns over completely.
pub const FULL: f32 = 0.5;

data! {
    /// What a roll needs to know besides the rest of the scene.
    #[derive(Copy, Default)]
    struct Tumble {
        /// Where the two roll to, across their bodies, and how far.
        side: V,
        long: f32,
        /// Where the player looks when it is over.
        wish: V,
        /// How far the head is tilted to the right, in radians.
        roll: f32,
        /// Seconds without floor.
        air: f32,
    }
}

fn soft(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn turned(f: V, by: f32) -> V {
    f * by.cos() + V(-f.2, 0., f.0) * by.sin()
}

/// Two bodies in each other's arms: the neck of the lower one, the way from the feet to the
/// head, and the way from the victim to the player.
#[derive(Clone, Copy)]
pub struct Pair {
    pub neck: V,
    pub up: V,
    pub out: V,
}

impl Finish {
    pub fn rolls(&self) -> bool {
        self.blow == Blow::Tackle
    }
    /// How far round they are, 0..1. Quickly up to speed, and evenly from there.
    pub fn round(&self, t: f32) -> f32 {
        const RAMP: f32 = 0.27;
        let x = ((t - TURN.0) / (TURN.1 - TURN.0)).clamp(0., 1.);
        let way = |x: f32| if x < RAMP { x * x / (2. * RAMP) } else { x - RAMP * 0.5 } / (1. - RAMP);
        if x > 0.5 { 1. - way(1. - x) } else { way(x) }
    }
    /// The hands let go when that much of the roll is over.
    pub fn pushes(&self, t: f32) -> bool {
        self.round(t) > PUSH
    }
    /// The way of the middle: along the floor, and up when the player lies below.
    fn drift(&self, t: f32, lift: f32) -> V {
        let r = self.round(t);
        let a = r * std::f32::consts::TAU;
        self.tumble.side * (self.tumble.long * r) + Y * (lift * (1. - a.cos()))
    }
    /// The way from the victim to the player once both lie there.
    fn over(&self, t: f32) -> V {
        let a = self.round(t) * std::f32::consts::TAU;
        Y * a.cos() + self.tumble.side * a.sin()
    }
    pub fn pair(&self, t: f32) -> Pair {
        let p = self.sunk(t);
        let up = (Y * (1. - p) + self.ahead * (0.2 + 0.8 * p)).unit();
        let back = Y * up.dot(self.ahead) - self.ahead * up.1;
        let a = self.round(t) * std::f32::consts::TAU;
        let out = back * a.cos() + self.tumble.side * a.sin();
        Pair { neck: self.neck_at(t) + self.drift(t, 0.035) + (back - out) * HALF, up, out }
    }
    /// Where the player's feet belong.
    fn track(&self, t: f32) -> V {
        let at = self.neck_at(t) + self.tumble.side * (self.tumble.long * self.round(t)) - self.ahead * (0.42 * self.sunk(t) + 0.10);
        V(at.0, self.spot.1 + self.perch * (1. - self.sunk(t)), at.2)
    }
    /// How much the hands belong to the scene. On the way up the player has them back.
    pub fn held(&self) -> f32 {
        if self.rolls() { 1. - soft((self.t - STAND) / 0.28) } else { 1. }
    }
    /// How low on one knee, 0..1: on the way up.
    pub fn on_a_knee(&self) -> f32 {
        soft((self.t - RISE) / 0.20) * (1. - soft((self.t - STAND - 0.06) / 0.30))
    }
}

impl Game {
    /// Would bare hands become a roll with this one? Room is only looked for at the impact.
    pub fn steep(&self, i: usize) -> bool {
        self.plunge.top - self.guards[i].b.p.1 >= HIGH && self.guards[i].seated < 0.5
    }
    /// The scene, if it is a roll.
    pub fn rolling(&self) -> Option<&Finish> {
        self.finish.as_ref().filter(|f| f.rolls())
    }
    /// The player lies on the floor or leaves it, and stands up straight only from here on.
    pub fn floored(&self) -> bool {
        self.rolling().is_none_or(|f| f.t < STAND)
    }
    /// How far the picture is turned round, in radians: to the right.
    pub fn upset(&self) -> f32 {
        if self.third || self.remote.is_some() {
            return 0.;
        }
        self.rolling().map_or(0., |f| f.tumble.roll * soft(f.weight))
    }

    /// Room for two people who roll away from `spot`, best where the player wants to go: the
    /// way the bodies fall, the way they roll, and how far. Nothing if there is none.
    pub fn landing_strip(&self, spot: V, wish: V) -> Option<(V, V, f32)> {
        let mut w = near(&self.scene(), spot, V(0.3, 1., 0.3), 4.2);
        // Whoever stands there is as much in the way as a wall.
        w.extend(self.guards.iter().filter(|g| g.up() && (g.b.p - spot).len() > 0.05 && (g.b.p - spot).len() < 5.).map(|g| bounds(g.b.p, V(0.30, 0.8, 0.30))));
        // Nobody rolls about on a skylight.
        for b in &mut w {
            if matches!(b.kind, Kind::Glass | Kind::Vent) && (b.top() - spot.1).abs() < 0.2 {
                b.h.1 += 0.3;
            }
        }
        for by in [0f32, 0.45, -0.45, 0.9, -0.9, 1.4, -1.4, 2., -2.] {
            for long in LONG {
                for hand in [1f32, -1.] {
                    let way = turned(wish, by);
                    let ahead = turned(way, -ACROSS * hand);
                    let side = V(-ahead.2, 0., ahead.0) * hand;
                    if self.strip_is_free(&w, spot, ahead, side, long) {
                        return Some((ahead, side, long));
                    }
                }
            }
        }
        None
    }
    fn strip_is_free(&self, w: &[Block], spot: V, ahead: V, side: V, long: f32) -> bool {
        let at = |a: f32, s: f32| spot + ahead * a + side * s;
        // Level floor under everything, and a step farther, because the limp one goes on for
        // a bit. A table, a crate and a wall are too high for it, an edge or a step too low.
        let level = |q: V| (below(w, q + Y * 0.95, 1.2) - 0.95).abs() < 0.12;
        // Posts and rails are thinner than the grid, so look for boxes that touch each other.
        let thin = |q: V| w.iter().any(|b| b.overlaps(Block::new(q + Y * 0.5, V(0.22, 0.3, 0.22))));
        let steps = 4 + (long / 0.3) as i32;
        for k in -1..=steps + 2 {
            let s = k as f32 * 0.3;
            for a in [-0.35, 0., 0.35, 0.7, 1.05, 1.25] {
                let q = at(a, s);
                // Far out there only has to be some floor.
                let fits = if s > long + 0.7 { below(w, q + Y * 0.95, 1.4) < 1.4 } else { level(q) && !thin(q) };
                if !fits || self.pool_at(q + Y * 0.05).is_some() || self.fires.iter().any(|f| f.vigor() > 0.1 && f.touches(q, 0.35)) {
                    return false;
                }
            }
        }
        // Nothing overhead on the way down, and room to stand at the end.
        let end = at(0.20, long);
        let body = |q: V| bounds(q + Y * 0.14, V(HUMAN.0, HUMAN.1 - 0.07, HUMAN.2));
        clear(w, spot + Y * 1.7, at(1., 0.) + Y * 0.5)
            && clear(w, spot + Y * 1.2, end + Y * 1.2)
            && !w.iter().any(|b| b.overlaps(body(end)))
    }

    /// Take the player's body along. Runs just before it moves.
    pub fn ride_along(&mut self, dt: f32) {
        let Some(f) = self.finish.filter(|f| !f.over) else { return };
        let to = f.track(f.t + dt) - self.b.p;
        let down = f.sunk(f.t) >= 1.;
        let to = if down { to.flat() } else { to };
        self.b.v = to.unit() * (to.len() / dt.max(1e-5)).min(16.) + Y * (22. * dt);
        if down {
            self.b.v.1 = -1.;
        }
    }

    /// Push limp body number `n` along its part of the roll. Hips and shoulders are led, the
    /// rest hangs on to them: that is why nothing has to be done when the hands let go.
    pub fn roll_along(&mut self, n: usize, f: &Finish) -> f32 {
        let dt = f.lapse.max(1e-5);
        let j = &mut self.limps[n].joints;
        if f.pushes(f.t) {
            if !f.pushes(f.t - dt) {
                // Away with them, over the player's knee.
                j.push(f.tumble.side * 0.9 + Y * 0.5);
            }
            return dt;
        }
        let place = |t: f32| {
            let p = f.pair(t);
            let front = if f.front { p.out } else { p.out * -1. };
            let left = cross(p.up, front);
            let at = |up: f32, side: f32, ahead: f32| p.neck + p.up * up + left * side + front * ahead;
            [
                (SHOULDER, at(-0.075, 0.201, 0.)),
                (SHOULDER + 1, at(-0.075, -0.201, 0.)),
                (WAIST, at(-0.33, 0., 0.)),
                (HIP, at(-0.578, 0.0845, 0.)),
                (HIP + 1, at(-0.578, -0.0845, 0.)),
                (HEAD, at(0.165, 0., 0.03)),
                // The legs come along stretched, or a boot swings past the player's face.
                (KNEE, at(-0.95, 0.11, 0.05)),
                (KNEE + 1, at(-0.94, -0.10, 0.09)),
                (ANKLE, at(-1.31, 0.13, -0.03)),
                (ANKLE + 1, at(-1.29, -0.11, -0.05)),
                // Both arms are held to the body.
                (ELBOW, at(-0.32, 0.27, 0.05)),
                (ELBOW + 1, at(-0.32, -0.27, 0.05)),
                (HAND, at(-0.58, 0.22, 0.16)),
                (HAND + 1, at(-0.58, -0.22, 0.16)),
            ]
        };
        let (was, now) = (place(f.t - dt), place(f.t));
        // They were standing or walking a moment ago: the hold closes, it does not snap.
        let firm = soft(f.t / 0.14);
        for ((k, goal), (_, old)) in now.into_iter().zip(was) {
            let share = match k {
                SHOULDER | 4 => 0.35 + 0.65 * firm,
                HEAD => 0.35 * firm,
                6..=9 => 0.25 * firm,
                // On the way down they slip away under the weight.
                10..=13 => 0.45 * soft((f.t - 0.5 * f.fall) / 0.10),
                _ => firm,
            };
            let v = (goal - old) * (1. / dt) + (goal - j.p[k]) * (1. / dt).min(20. + 100. * firm);
            let v = v * (20. / v.len().max(20.));
            j.v[k] = j.v[k] + (v - j.v[k]) * share;
        }
        dt
    }

    /// The eyes and the view, once per step after everybody has moved. finisher.rs has moved
    /// the clocks on already, and fades the scene out when it is over.
    pub fn tumbling(&mut self, f: &mut Finish, dt: f32) {
        let t = f.t;
        let whole = !self.third && self.nodding >= FULL;
        let long = f.fall * 1.05;
        let come = soft(t / long);
        let on = {
            let s = (t / long).clamp(0., 1.);
            long * s * (1. - s) * (1. - s)
        };
        let up = soft((t - RISE) / (END - 0.10 - RISE));
        // On the player's own side of the two, the cheek behind the other one's shoulder.
        // Without the full turn the eyes stay above them.
        let out = if whole { f.over(t) * 0.27 } else { Y * (0.62 - 0.12 * (f.round(t) * std::f32::consts::TAU).sin().abs()) };
        // Under the other one there still has to be room between the eyes and the floor.
        let lift = f.drift(t, if whole { 0.085 } else { 0. });
        let goal = f.neck_calm() + lift + Y * HALF + out - f.ahead * 0.34;
        // Straightening up at an even pace, unless there is something overhead.
        let bent = if self.crouch && t > STAND + 0.05 { 1. } else { 1. - soft((t - RISE - 0.06) / (END - 0.12 - RISE)) };
        let usual = self.b.p + Y * (1.62 - 0.62 * bent);
        let goal = goal + (usual - goal) * up;
        let mut eye = f.eye0 + (goal - f.eye0) * come + f.rush * on;
        // Never through a wall, whatever the scene would like.
        let chest = self.b.p + Y * (0.42 + 0.5 * up);
        let way = eye - chest;
        let room = wall(&self.scene(), chest, way.unit()) - 0.13;
        if room < way.len() {
            eye = chest + way.unit() * room.max(0.);
        }
        f.eye = eye;

        // The view: from where it was, along the two bodies while they turn, past the one who
        // lies there, and up to where the player was looking.
        let start = |yaw: f32, pitch: f32| V(yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos());
        let (yaw, pitch) = (f.yaw0 + f.turning.0 * on, (f.pitch0 + f.turning.1 * on).clamp(-1.45, 1.45));
        let from = (start(yaw, pitch), start(yaw, pitch + 1.5708));
        let n = if whole { f.over(t) } else { Y };
        // From outside a camera that swings along would only lose the two.
        let along = if self.third { f.tumble.wish } else if whole { f.ahead } else { (f.ahead + f.tumble.wish).unit() };
        let (s, c) = 0.62f32.sin_cos();
        let roll = (along * c - n * s, n * c + along * s);
        let blend = |a: (V, V), b: (V, V), k: f32| (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k);
        let look = blend(from, roll, come);
        let level = |down: f32| (f.tumble.wish * down.cos() - Y * down.sin(), Y * down.cos() + f.tumble.wish * down.sin());
        let look = blend(look, level(0.60 - 0.48 * soft((t - STAND) / 0.46)), soft((t - RISE + 0.04) / 0.40));
        let d = look.0.unit();
        let up = (look.1 - d * d.dot(look.1)).unit();
        self.yaw = d.0.atan2(-d.2);
        self.pitch = d.1.clamp(-1., 1.).asin().clamp(-1.52, 1.52);
        let right = self.right();
        let over = cross(right, d);
        f.tumble.roll = up.dot(right).atan2(up.dot(over));
        if !whole {
            // A dip and a tilt, less of it the calmer the head is meant to be.
            let k = 0.05 + 0.40 * self.nodding.clamp(0., 1.);
            f.tumble.roll += (f.round(t) * std::f32::consts::TAU).sin() * k;
        }
        // The floor may be gone: a lift, a broken pane.
        f.tumble.air = if self.b.ground || f.sunk(t) < 1. { 0. } else { f.tumble.air + dt };
    }

    /// What is heard of it, each at its moment.
    pub fn grunts(&mut self, f: &Finish, passed: &dyn Fn(f32) -> bool) {
        let floor = self.floor_at(self.b.p);
        if passed(f.down()) {
            // Two people and all they carry.
            self.sounds.extend([Cue::Body(f.neck), Cue::Gear(f.neck), Cue::Land(floor, 0.35 + 0.3 * f.hard)]);
            self.noise.push((f.neck, 6.));
            if self.drenched(f.neck + Y * 0.3) {
                self.slosh(f.neck - f.ahead * 0.25 - Y * (LOW - 0.04), f.hard);
            }
        }
        // The player's own back, halfway round.
        if passed(0.54) {
            self.sounds.extend([Cue::Slide, Cue::Land(floor, 0.2)]);
        }
        if passed(0.70) {
            // Breath, and a push.
            self.sounds.push(Cue::Heave);
        }
        if passed(STAND - 0.06) {
            self.sounds.push(Cue::Mantle);
        }
    }

    /// The player's whole body as it lies there, seen from outside: where the feet are, its left,
    /// its up and its front, and how much that counts instead of standing, 0..1.
    pub fn sprawl(&self) -> Option<([V; 4], f32)> {
        // Head first during the last part of the leap.
        let tilt = |by: f32, a: V| (Y * by.cos() + a * by.sin(), a * by.cos() - Y * by.sin());
        const DIVE: f32 = 0.95;
        let frame = |feet: V, up: V, front: V| [feet, cross(up, front), up, front];
        if let Some((i, false)) = self.pounce.filter(|p| self.steep(p.0)) {
            let k = self.folded();
            let _ = i;
            let (up, front) = tilt(DIVE * k, self.dir().flat().unit());
            return (k > 0.).then(|| (frame(self.b.p + Y * (0.95 * k) - up * (0.95 * k), up, front), 1.));
        }
        let f = self.rolling()?;
        let p = f.sunk(f.t);
        let (up, front) = tilt(DIVE + (1.5708 - DIVE) * p, f.ahead);
        let a = f.round(f.t) * std::f32::consts::TAU;
        let out = front * -a.cos() + f.tumble.side * a.sin();
        let pair = f.pair(f.t);
        let lying = pair.neck + pair.out * (HALF * 2. - 0.02) - up * 1.46 - Y * (0.16 * soft((f.round(f.t) - PUSH) / 0.30));
        let dive = self.b.p + Y * 0.95 - up * 0.95;
        let feet = dive + (lying - dive) * soft(f.t / f.fall);
        let w = (1. - soft((f.t - RISE) / 0.40)) * soft(f.weight);
        (w > 0.).then(|| (frame(feet, up, out * -1.), w))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::finisher::tests::above;
    const DT: f32 = 1. / 120.;

    fn step(g: &mut Game) {
        g.tick(DT, &[0; 512]);
    }
    /// Drop onto the first guard with bare hands and go on until the scene has run for `t`.
    fn until(up: f32, t: f32) -> Game {
        let mut g = above(up);
        g.guards[0].stun = 9.;
        g.choke();
        for _ in 0..400 {
            if g.finish.is_some_and(|f| f.t >= t) {
                return g;
            }
            step(&mut g);
        }
        panic!("from {up} m nobody was hit")
    }
    /// Let everything come to its end.
    fn rest(g: &mut Game) {
        for _ in 0..480 {
            step(g);
        }
    }

    #[test]
    fn from_high_up_bare_hands_end_in_a_roll_and_from_low_down_in_a_blow() {
        for (up, rolls) in [(2.4, false), (3., false), (3.6, true), (5., true), (9., true)] {
            let g = until(up, 0.01);
            assert_eq!(g.rolling().is_some(), rolls, "{up} m");
        }
        // The blade does what it always did.
        let mut g = above(6.);
        g.attack(true);
        for _ in 0..200 {
            step(&mut g);
            assert!(g.rolling().is_none());
        }
        assert!(g.guards[0].hp <= 0);
    }
    #[test]
    fn whoever_is_rolled_over_sleeps_and_nobody_beside_them_is_hurt() {
        let mut g = until(5., 0.01);
        let before = g.guards[1].hp;
        assert!(g.noise.len() + g.sounds.len() > 0);
        rest(&mut g);
        let (a, b) = (&g.guards[0], &g.guards[1]);
        assert!(a.sleep && a.hp > 0 && b.hp == before && !b.sleep, "{} {}", a.hp, b.hp);
        assert_eq!((g.tally.kills, g.tally.civilians, g.tally.subdued), (0, 0, 1));
        assert!(g.hp == 100. && g.finish.is_none() && g.b.ground);
        // Beside them, and not on top of them.
        let far = (a.b.p - g.b.p).flat().len();
        assert!((0.4..2.2).contains(&far), "they lie {far} m away");
    }
    /// The price of peace: clearly slower than the blade, and no way out of it.
    #[test]
    fn a_roll_takes_longer_than_a_kill_and_cannot_be_cut_short() {
        let time = |lethal: bool, keys: &[usize]| {
            let mut g = above(5.);
            g.guards.truncate(1);
            if lethal { g.attack(true) } else { g.choke() }
            let mut down = [0; 512];
            let mut n = 0;
            for _ in 0..500 {
                if g.staged() {
                    keys.iter().for_each(|&k| down[k] = 1);
                    if n % 7 == 0 && !keys.is_empty() {
                        g.attack(true);
                        g.attack(false);
                    }
                    n += 1;
                }
                g.tick(DT, &down);
            }
            assert!(g.finish.is_none());
            n as f32 * DT
        };
        let (kill, whole, hurried) = (time(true, &[]), time(false, &[]), time(false, &[26]));
        assert!((1.4..=1.6).contains(&whole) && whole > kill + 0.55, "{kill} {whole}");
        assert!(hurried > 1.35, "{hurried}");
    }
    /// The way the whole picture is turned: ahead, up.
    fn picture(g: &Game) -> (V, V) {
        let (_, yaw, pitch, roll) = g.sight();
        let d = V(yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos());
        let r = V(yaw.cos(), 0., yaw.sin());
        (d, cross(r, d) * roll.cos() + r * roll.sin())
    }
    #[test]
    fn the_picture_turns_over_once_without_a_jump_or_only_tilts_when_the_head_is_to_be_calm() {
        for (nodding, third) in [(1., false), (0.5, false), (0.4, false), (0., false), (1., true)] {
            let mut g = until(5., 0.);
            (g.nodding, g.third) = (nodding, third);
            let mut last = (g.sight().0, picture(&g));
            let (mut lowest, mut fast, mut low) = (1f32, 0f32, 9f32);
            for _ in 0..260 {
                step(&mut g);
                let now = (g.sight().0, picture(&g));
                if !third {
                    assert!((now.0 - last.0).len() < 0.2, "{nodding}: the eyes jump by {:?}", now.0 - last.0);
                    let by = now.1.0.dot(last.1.0).min(now.1.1.dot(last.1.1)).clamp(-1., 1.).acos().to_degrees() / DT;
                    // The blow itself shakes the head.
                    if g.finish.is_none_or(|f| f.since > 0.08 && (f.t - f.down()).abs() > 0.07) {
                        fast = fast.max(by);
                    }
                    low = low.min(g.eye().1);
                    let head = bounds(g.sight().0 - Y * 0.05, V(0.05, 0.05, 0.05));
                    assert!(!g.w.iter().any(|b| b.overlaps(head)), "{nodding}: the eyes are in the floor at {:?}", g.sight().0);
                }
                lowest = lowest.min(now.1.1.1);
                last = now;
            }
            if third || nodding < FULL {
                assert!(lowest > if third { 0. } else { 0.25 }, "{nodding}: the horizon turned until {lowest}");
                assert!(third || low > 0.7, "{nodding}: the eyes go down to {low}");
            } else {
                assert!(lowest < -0.7, "{nodding}: it only got to {lowest}");
            }
            println!("{nodding}: {fast} degrees a second at most");
            assert!(fast < 700., "{nodding}: {fast} degrees a second");
            let (.., roll) = g.sight();
            assert!(roll.abs() < 0.03 && (-0.3..0.05).contains(&g.pitch), "it ends tilted by {roll}, looking at {}", g.pitch);
            assert!(poise::wrap(g.yaw).abs() < 0.4, "and somewhere else: {}", g.yaw);
        }
    }
    /// The way out of the roll is as soft as that of every other scene.
    #[test]
    fn the_picture_never_stops_dead_when_the_player_stands_again() {
        let mut g = until(5., END - 0.35);
        g.nodding = 0.;
        (0..6).for_each(|_| step(&mut g));
        let mut last = g.sight();
        step(&mut g);
        let mut v = (g.sight().0 - last.0, g.sight().2 - last.2);
        last = g.sight();
        for _ in 0..120 {
            step(&mut g);
            let n = (g.sight().0 - last.0, g.sight().2 - last.2);
            assert!((n.0 - v.0).len() / DT < 1. && (n.1 - v.1).abs() / DT < 0.9, "{:?}: {v:?} {n:?}", g.finish.map(|f| f.t));
            (last, v) = (g.sight(), n);
        }
        assert!(g.finish.is_none() && !g.crouch);
    }
    #[test]
    fn without_room_it_is_a_blow_and_with_some_the_roll_finds_it() {
        let walled = |walls: &[Block]| {
            let mut g = above(5.);
            g.guards.truncate(1);
            g.w.extend_from_slice(walls);
            g.choke();
            while g.finish.is_none() {
                step(&mut g);
            }
            let rolls = g.rolling().is_some();
            for _ in 0..400 {
                step(&mut g);
                let body = bounds(g.b.p + Y * 0.02, V(0.30, 0.5, 0.30));
                assert!(!g.w.iter().any(|b| b.overlaps(body)), "the player is in a wall at {:?}", g.b.p);
            }
            assert!(g.guards[0].sleep && g.b.ground && g.b.p.1.abs() < 0.05, "{:?}", g.b.p);
            rolls
        };
        let post = |x: f32, z: f32| Block::new(V(x, 1., z), V(0.1, 1., 0.1));
        assert!(walled(&[]));
        // A wall right ahead: along it.
        assert!(walled(&[Block::new(V(0., 2., -2.4), V(9., 2., 0.2))]));
        // A pit of a room.
        let pit = [V(0., 0.6, -2.2), V(0., 0.6, 0.6), V(-1.4, 0.6, -1.), V(1.4, 0.6, -1.)];
        let pit = pit.map(|p| Block::new(p, if p.0 == 0. { V(2., 0.6, 0.1) } else { V(0.1, 0.6, 2.) }));
        assert!(!walled(&pit));
        // Posts all around.
        assert!(!walled(&[post(1.1, -1.), post(-1.1, -1.), post(0., -2.1), post(0.8, -1.9), post(-0.8, -1.9), post(0., 0.6), post(0.9, 0.), post(-0.9, 0.)]));
    }
    #[test]
    fn nobody_rolls_over_an_edge() {
        for turn in 0..12 {
            let mut g = above(5.);
            g.guards.truncate(1);
            // A roof of four by four metres, high above everything.
            g.w = vec![Block::new(V(0., -0.5, -1.), V(2.6, 0.5, 2.6)), Block::new(V(0., -30., 0.), V(60., 0.5, 60.))];
            g.yaw = turn as f32 * 0.5236;
            g.b.p = g.guards[0].b.p + Y * 5. - g.dir().flat().unit() * 0.4;
            g.choke();
            rest(&mut g);
            assert!(g.guards[0].sleep && g.guards[0].hp > 0 && g.guards[0].b.p.1 > -0.5, "{turn}: the guard fell to {:?}", g.guards[0].b.p);
            assert!(g.b.ground && g.b.p.1 > -0.1, "{turn}: the player fell to {:?}", g.b.p);
        }
    }
    #[test]
    fn heavy_armour_and_people_on_chairs_are_never_rolled_over() {
        for role in [Role::Enforcer, Role::Warden] {
            let mut g = above(5.);
            g.guards[0].role = role;
            g.guards[0].stun = 0.;
            g.choke();
            for _ in 0..300 {
                step(&mut g);
                assert!(g.rolling().is_none());
            }
            assert!(!g.guards[0].sleep && g.guards[0].hp > 0);
        }
        let mut g = above(5.);
        g.plunge.top = 9.;
        g.guards[0].seated = 1.;
        assert!(!g.steep(0));
    }
    /// A stray shot, a colleague who shakes them, a player who dies, a lift that leaves.
    #[test]
    fn whatever_happens_in_the_middle_the_scene_comes_to_its_end() {
        for t in [0.02, 0.15, 0.4, 0.6, 0.8, 1.1, 1.4] {
            // Killed by something else.
            let mut g = until(5., t);
            g.strike(0, 99, O, false);
            rest(&mut g);
            assert!(g.finish.is_none() && g.guards[0].hp <= 0 && g.b.ground, "killed at {t}");
            // Awake again.
            let mut g = until(5., t);
            g.guards[0].sleep = false;
            rest(&mut g);
            rest(&mut g);
            assert!(g.finish.is_none() && g.guards[0].hp > 0 && g.b.ground, "woken at {t}");
            // Taken away.
            let mut g = until(5., t);
            g.limps.clear();
            rest(&mut g);
            assert!(g.finish.is_none() && g.b.ground, "gone at {t}");
            // No floor any more.
            let mut g = until(5., t);
            g.w[0].p.1 -= 3.;
            rest(&mut g);
            assert!(g.finish.is_none() && g.b.ground && g.upset() == 0., "dropped at {t}");
            // The player can be hurt, and dies the right way up.
            let mut g = until(5., t);
            g.wounded(20., None);
            assert!(g.hp == 80.);
            g.wounded(200., None);
            for _ in 0..90 {
                step(&mut g);
                g.collapse(DT);
            }
            assert!(g.upset().abs() < 0.001 && g.sprawl().is_none(), "dead at {t}");
        }
    }
    #[test]
    fn a_save_in_the_middle_of_a_roll_goes_on_in_the_same_way() {
        for t in [0.05, 0.3, 0.7, 1.2] {
            // On the real street, because a save only fits the whole mission.
            let mut a = Game::new();
            a.menu = false;
            let i = a.guards.iter().position(|b| b.role == Role::Guard).unwrap();
            a.guards[i].b = body(V(0., 0., 14.));
            a.b = body(V(0., 1.2, 14.4));
            a.b.v = Y * -12.;
            a.plunge.top = 5.;
            a.bring_down(i, false);
            while a.finish.is_some_and(|f| f.t < t) {
                step(&mut a);
            }
            assert!(a.rolling().is_some());
            a.sounds.clear();
            let mut b: Game = store::decode(&store::encode(&a)).expect("the save cannot be read");
            for _ in 0..240 {
                step(&mut a);
                step(&mut b);
            }
            assert!(a.b.p == b.b.p && a.yaw == b.yaw && a.guards[i].b.p == b.guards[i].b.p, "saved at {t}");
        }
    }
    /// The player and whoever they hold move by the player's clock, the world by its own.
    #[test]
    fn overclock_does_not_tear_the_two_apart() {
        let mut g = above(5.);
        g.slow = 9.;
        g.choke();
        while g.finish.is_none() {
            step(&mut g);
        }
        let mut n = 0;
        while g.staged() {
            step(&mut g);
            n += 1;
            let Some(f) = g.rolling().copied().filter(|f| f.t > 0.2 && !f.pushes(f.t + 0.02) && !f.over) else { continue };
            let neck = g.limp(0).unwrap().joints.mid(SHOULDER);
            let far = (neck - (f.pair(f.t).neck - f.pair(f.t).up * 0.075)).len();
            assert!(far < 0.15, "{}: {far} m from the player's arms", f.t);
        }
        assert!((1.35..1.7).contains(&(n as f32 * DT)), "{} s", n as f32 * DT);
    }
    /// All over the real mission, wherever somebody can stand: nobody ends in a wall, over an
    /// edge or stuck, whether there is room for a roll or not.
    #[test]
    fn nobody_ends_in_a_wall_or_over_an_edge_anywhere_in_the_mission() {
        let tries: u32 = std::env::var("PLACES").ok().and_then(|s| s.parse().ok()).unwrap_or(140);
        let first: u32 = std::env::var("FIRST").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
        let mut fresh = Game::new();
        fresh.menu = false;
        for c in &mut fresh.cams {
            c.dead = true;
        }
        for _ in 0..30 {
            step(&mut fresh);
        }
        let w = fresh.scene();
        let next = std::sync::atomic::AtomicU32::new(first);
        let count = std::sync::Mutex::new(([0u32; 3], Vec::<String>::new()));
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| loop {
                    let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if seed >= first + tries {
                        break;
                    }
                    let mut n = seed.wrapping_mul(2654435761) ^ 0x9e37;
                    let mut luck = || {
                        n = n.wrapping_mul(1664525).wrapping_add(1013904223);
                        (n >> 8) as f32 / (1u32 << 24) as f32
                    };
                    let mut g = fresh.clone();
                    // Everybody who can be put to sleep takes a turn, and lands somewhere.
                    let them: Vec<usize> = (0..g.guards.len()).filter(|&i| {
                        let b = &g.guards[i];
                        b.up() && !b.machine() && !b.dormant && !matches!(b.role, Role::Enforcer | Role::Warden)
                    }).collect();
                    let i = them[(luck() * them.len() as f32) as usize % them.len()];
                    // Somewhere near where people stand anyway, because most of the map is roofs.
                    let near = g.guards[them[(luck() * them.len() as f32) as usize % them.len()]].b.p;
                    let spot = (0..200).find_map(|_| {
                        let q = near + V(luck() * 12. - 6., 0.6, luck() * 12. - 6.);
                        let deep = below(&w, q, 3.);
                        let q = q - Y * (deep - 0.01);
                        let fits = deep < 3. && [0., 1.25].iter().all(|up| !w.iter().any(|b| b.overlaps(bounds(q + Y * *up, HUMAN))));
                        fits.then_some(q)
                    });
                    let Some(spot) = spot else { continue };
                    g.guards[i].b = body(spot);
                    g.guards[i].b.ground = true;
                    g.guards[i].seated = 0.;
                    let a = luck() * 6.28;
                    g.guards[i].face = V(a.sin(), 0., a.cos());
                    g.yaw = luck() * 6.28;
                    g.pitch = -1.2;
                    g.b = body(spot + Y * 1.2);
                    g.b.v = Y * -12.;
                    g.plunge.top = spot.1 + 5.;
                    g.cheats.god = true;
                    g.bring_down(i, false);
                    let rolls = g.finish.filter(|f| f.rolls()).map(|f| f.tumble.long);
                    let tell = |g: &Game, what: &str| format!("{seed}: {what}, {rolls:?}, guard {i} from {spot:?}, the player at {:?}, the other at {:?}", g.b.p, g.guards[i].b.p);
                    let mut bad = Vec::new();
                    for k in 0..340 {
                        step(&mut g);
                        let head = bounds(g.sight().0 - Y * 0.03, V(0.03, 0.03, 0.03));
                        if g.rolling().is_some() && g.scene().iter().any(|b| b.overlaps(head)) {
                            bad.push(tell(&g, &format!("eyes in something at step {k}, frozen {} {:?} {:?} {:?}", g.frozen(), g.finish.map(|f| (f.t, f.eye)), g.sight().0, g.scene().iter().filter(|b| b.overlaps(head)).map(|b| (b.kind, b.p, b.h)).collect::<Vec<_>>())));
                            break;
                        }
                    }
                    let scene = g.scene();
                    let body = bounds(g.b.p + Y * 0.03, V(0.29, 0.48, 0.29));
                    if scene.iter().any(|b| b.overlaps(body)) {
                        bad.push(tell(&g, "the player is in something"));
                    }
                    if rolls.is_some() && (!g.b.ground || (g.b.p.1 - spot.1).abs() > 0.3) {
                        bad.push(tell(&g, "the player fell off"));
                    }
                    if rolls.is_some() && ((g.guards[i].b.p.1 - spot.1).abs() > 0.6 || g.guards[i].hp <= 0) {
                        bad.push(tell(&g, "the other one fell off or died"));
                    }
                    if g.finish.is_some() {
                        bad.push(tell(&g, "it does not end"));
                    }
                    let core = g.limp(i).map(|l| l.joints.core());
                    if core.is_some_and(|c| scene.iter().any(|b| b.holds(c))) {
                        bad.push(tell(&g, "the other one is in something"));
                    }
                    // And can walk away: some way is free.
                    let from = g.b.p;
                    let free = (0..4).any(|q| {
                        let mut g = g.clone();
                        g.yaw += q as f32 * 1.571;
                        let mut keys = [0; 512];
                        keys[26] = 1;
                        (0..60).for_each(|_| g.tick(DT, &keys));
                        (g.b.p - from).flat().len() > 0.4
                    });
                    if !free {
                        bad.push(tell(&g, "stuck"));
                    }
                    let mut c = count.lock().unwrap();
                    c.0[match rolls { None => 0, Some(l) if l < 1. => 1, _ => 2 }] += 1;
                    c.1.extend(bad);
                });
            }
        });
        let ([blows, short, long], bad) = count.into_inner().unwrap();
        println!("{long} long rolls, {short} short ones, {blows} blows");
        assert!(bad.is_empty(), "{} of {tries}:\n{}", bad.len(), bad.join("\n"));
        assert!(tries < 100 || long + short > tries / 8, "hardly ever any room: {long} {short} {blows}");
    }
}

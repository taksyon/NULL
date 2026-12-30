//! Assassinations from close behind: who can be taken, in which way, and the second that
//! follows.
//!
//! One press of BLADE near somebody who suspects nothing. The rules are done with it at
//! once: the victim is dead, counted and heard exactly as after a silent cut. What follows
//! is the picture of it. For about a second this file moves four things:
//!
//! * the player's feet: a short glide to where the hands can reach, never through
//!   anything and never off an edge ([`Game::stalk`]);
//! * the player's eyes and view, which come back to where they were ([`Game::slaying`]);
//! * the victim. No clip does this, because two bodies have to fit each other. The sixteen
//!   joints of ragdoll.rs are led along the tables in score.rs. When the hands let go, the
//!   same joints with the same speeds go on by themselves, so nobody ever sees where the
//!   acting ends and the falling begins;
//! * what is heard and what bleeds, each at its moment.
//!
//! The hands are placed by knifework.rs when the picture is drawn, on the victim as drawn.
//!
//! The scene decides nothing. Whoever walks on or strikes towards its end gets their body
//! back at once.
use super::*;
use crate::arteries::gushes;
use crate::motion::{Act, Look};
use crate::headwork::Nod;
use crate::ragdoll::{cross, Joints, ANKLE, ELBOW, HAND, HEAD, HIP, KNEE, SHOULDER, TOE, WAIST};
use crate::score::{beats, keys, Part};

data! {
    /// The ways to do it.
    enum Way {
        /// A hand over the mouth, the blade across the throat.
        Hush,
        /// An arm around the neck, the blade in under the ribs.
        Through,
        /// A kick into the knee, the blade down behind the collarbone.
        Kneel,
        /// Heavy armour: the blade finds the gap under the rim of the helmet.
        Rim,
        /// Somebody who looks this way and sees nothing: up under the chin.
        Chin,
        /// Somebody on a chair: the head back over the rest.
        Seat,
    }
}
data! {
    #[derive(Copy)]
    struct Slay {
        victim: usize,
        way: Way,
        /// Seconds since the hands began to reach, and how much faster than usual they pass.
        /// Whoever comes from farther away starts below zero, `wait` seconds earlier.
        t: f32,
        wait: f32,
        pace: f32,
        /// Until then the player has glided to their place.
        arrive: f32,
        /// Which way the victim looks once the hands are on them, and how far they were
        /// turned away from that, in radians.
        ahead: V,
        turned: f32,
        /// The victim's feet, and how tall they are: 1 is as usual.
        spot: V,
        tall: f32,
        /// The player's feet, at first and later.
        from: V,
        stand: V,
        /// The view as the scene left it after the last step, and how much of it is the
        /// scene's doing: to the right and up, in radians.
        view: V,
        added: V,
        /// Where the scene wants the eyes, and how much that counts.
        eye: V,
        weight: f32,
        /// How far the mouse has turned since the scene could be ended, in radians.
        turns: f32,
        /// The hands have let go of the victim.
        loose: bool,
        /// The player has control again and the scene is fading out.
        over: bool,
    }
}
data! {
    /// What is left of a scene for as long as the body lies there.
    #[derive(Copy)]
    struct Remains {
        who: usize,
        /// Seconds since the key was pressed, and since the blade went in.
        t: f32,
        since: f32,
        /// How far the head is turned on its neck, in radians.
        twist: f32,
        /// Where the weapon or the umbrella was dropped, and which way it points.
        gun: Option<(V, f32)>,
        /// The knees and the body have been heard coming down.
        knees: bool,
        down: bool,
    }
}
data! {
    /// Everything the game remembers about it.
    #[derive(Default)]
    struct Assassin {
        now: Option<Slay>,
        /// The latest ways, newest first, so that nothing is seen twice in a row.
        last: Vec<Way>,
        dead: Vec<Remains>,
    }
}

/// How the picture shows somebody's last moments. Travels along in [`Motion`].
#[derive(Clone, Copy, Debug)]
pub struct Last {
    /// Seconds since the hands came, and since the blade went in (below zero: not yet).
    pub t: f32,
    pub since: f32,
    pub twist: f32,
    /// How far the fists are closed, left and right.
    pub fists: [f32; 2],
    /// How much of the hands belongs to the arm that holds them.
    pub clings: f32,
    pub way: Way,
    /// The weapon or umbrella on the floor, seen from where the body is drawn, and which way
    /// it points.
    pub gun: Option<(V, f32)>,
}

/// What is heard of the hands, the blade and the boot, and when. The knees, the weapon and the
/// body are heard when they touch the floor.
fn noises(way: Way) -> &'static [(f32, Cue)] {
    match way {
        Way::Hush => &[(0.09, Cue::Muffle(false)), (0.31, Cue::Slit)],
        Way::Through => &[(0.06, Cue::Seize), (0.315, Cue::Plunge), (0.50, Cue::Wrench), (0.60, Cue::Draw)],
        Way::Kneel => &[(0.07, Cue::Seize), (0.14, Cue::Kick), (0.395, Cue::Plunge), (0.51, Cue::Wrench), (0.60, Cue::Draw)],
        Way::Rim => &[(0.06, Cue::Seize), (0.335, Cue::Plunge), (0.50, Cue::Wrench), (0.595, Cue::Kick), (0.61, Cue::Draw)],
        Way::Chin => &[(0.07, Cue::Muffle(false)), (0.315, Cue::Plunge), (0.49, Cue::Wrench), (0.56, Cue::Draw)],
        Way::Seat => &[(0.06, Cue::Seize), (0.335, Cue::Plunge), (0.52, Cue::Slit)],
    }
}

/// How far away somebody may be, from the player's eyes to the middle of their body, and
/// how far beside the middle of the view. As far as an ordinary cut reaches, so that nobody
/// who suspects nothing ever just falls over two steps away.
const REACH: f32 = 3.1;
const BESIDE: f32 = 0.60;
/// How far the middle of the body can be beyond the edge on which it stands: half its width.
const EDGE: f32 = 0.34;
/// From here on walking or striking ends the scene.
const FREE: f32 = 0.70;
/// Seconds the last part takes, when the player's own eyes take over again.
const FADE: f32 = 0.26;
/// How much of the mouse still counts while the scene has the view. Whoever turns that far
/// (radians) towards its end wants to look elsewhere, and ends it like somebody who walks.
const MOUSE: f32 = 0.30;
const TURNS: f32 = 0.14;
/// Seconds in which the view comes up again. Until then it follows the body down.
const RISE: f32 = 0.38;
/// Seconds after the key until a weapon or an open umbrella lies on the floor.
pub const LANDS: f32 = 0.44;
pub const FLIES: f32 = 0.65;

fn soft(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// Turn a direction. `by` is in degrees: bent forward, turned to the left, tilted to the
/// left, as the person themselves would say. +X is their left and +Z ahead.
pub fn lean(v: V, by: V) -> V {
    let [f, l, s] = [by.0, by.1, by.2].map(f32::to_radians);
    let v = V(v.0 * s.cos() + v.1 * s.sin(), v.1 * s.cos() - v.0 * s.sin(), v.2);
    let v = V(v.0, v.1 * f.cos() - v.2 * f.sin(), v.2 * f.cos() + v.1 * f.sin());
    V(v.0 * l.cos() + v.2 * l.sin(), v.1, v.2 * l.cos() - v.0 * l.sin())
}
/// Turn a point from "facing +Z" to "facing `f`".
pub fn facing(q: V, f: V) -> V {
    V(f.2, 0., -f.0) * q.0 + Y * q.1 + f * q.2
}
/// A direction, `by` radians farther to the left.
fn veer(f: V, by: f32) -> V {
    V(f.0 * by.cos() + f.2 * by.sin(), 0., f.2 * by.cos() - f.0 * by.sin())
}

/// How tall somebody is, compared to most people. The same as in actor.rs.
pub fn tall(look: Look) -> f32 {
    match look {
        Look::Enforcer | Look::Hunter => 1.07,
        Look::Civilian(n) => [1., 0.96, 1.03, 0.94, 1.05][(n as usize + n as usize / 5) % 5],
        _ => 1.,
    }
}

/// Two bones from `a` to `b`, `one` and `two` long, that bend towards `out`. Returns the
/// joint between them, and the end if `b` is too far away.
fn hinge(a: V, b: V, one: f32, two: f32, out: V) -> (V, V) {
    let most = (one + two) * 0.995;
    let way = b - a;
    let far = way.len().clamp((one - two).abs() + 0.02, most);
    let n = way.unit();
    let along = (one * one - two * two + far * far) / (2. * far);
    let side = (out - n * n.dot(out)).unit();
    (a + n * along + side * (one * one - along * along).max(0.).sqrt(), a + n * far)
}

/// The joints of the victim at time `t`, standing at the origin and looking along +Z.
pub fn pose(way: Way, t: f32) -> [V; ragdoll::JOINTS] {
    let at = |part: Part| score::flow(keys(way, part), t);
    let (hips, pelvis, chest, head) = (at(Part::Hips), at(Part::Pelvis), at(Part::Chest), at(Part::Head));
    let mut p = [O; ragdoll::JOINTS];
    let low = |v: V| hips + lean(v, pelvis);
    (p[HIP], p[HIP + 1], p[WAIST]) = (low(X * 0.0845), low(X * -0.0845), low(Y * 0.248));
    let mid = p[WAIST] + lean(Y * 0.254, chest);
    let across = lean(X * 0.201, chest);
    (p[SHOULDER], p[SHOULDER + 1]) = (mid + across, mid - across);
    p[HEAD] = mid + lean(Y * 0.075, chest) + lean(V(0., 0.163, 0.030), head);
    let (elbows, knees, heels) = (at(Part::Elbows), at(Part::Knees), at(Part::Heels));
    let others = score::flow_q(keys(way, Part::Elbows), t);
    for (k, side) in [(0, 1.), (1, -1.)] {
        // Arms: the elbows point where the table says, seen from the chest.
        let hand = at(if k == 0 { Part::Left } else { Part::Right });
        let out = if k == 0 { elbows } else { others };
        let out = lean(V(side * out.0, out.1, out.2), chest);
        (p[ELBOW + k], p[HAND + k]) = hinge(p[SHOULDER + k], hand, 0.272, 0.330, out);
        // Legs: the ball of the foot stays where it is, the heel comes up.
        let ball = at(if k == 0 { Part::LeftFoot } else { Part::RightFoot });
        let heel = lean(V(side * 0.03, -0.078, 0.108), V(if k == 0 { heels.0 } else { heels.1 }, 0., 0.));
        let out = lean(V(side * if k == 0 { knees.0 } else { knees.1 }, 0., 1.), V(0., pelvis.1, 0.));
        (p[KNEE + k], p[ANKLE + k]) = hinge(p[HIP + k], ball - heel, 0.381, 0.378, out);
        p[TOE + k] = p[ANKLE + k] + heel;
    }
    p
}
/// How far the head of that pose is turned on its neck, beyond what follows from where the
/// joints are. droop.rs swings it there the shortest way, and this is the rest.
pub fn twist(way: Way, t: f32) -> f32 {
    let [chest, head] = [Part::Chest, Part::Head].map(|p| score::flow(keys(way, p), t));
    let up = V(0., 0.163, 0.030).unit();
    let (a, b) = (lean(up, chest), lean(up, head));
    // The shortest turn that takes `a` to `b`.
    let swing = |v: V| v - (a + b) * ((a + b).dot(v) / (1. + a.dot(b)).max(0.05)) + b * (2. * a.dot(v));
    let side = |v: V| (v - b * b.dot(v)).unit();
    let (have, want) = (side(swing(lean(X, chest))), side(lean(X, head)));
    cross(have, want).dot(b).atan2(have.dot(want))
}

impl Slay {
    /// How much of the time from the press of the key until `by` has passed, 0..1.
    pub fn came(&self, by: f32) -> f32 {
        ((self.t + self.wait) / (by + self.wait)).clamp(0., 1.)
    }
    pub fn beats(&self) -> score::Beats {
        beats(self.way)
    }
    /// Which way the victim is turned at time `t`.
    fn face(&self, t: f32) -> V {
        veer(self.ahead, self.turned * (1. - soft((t - 0.05) / 0.20)))
    }
    /// The victim's joints at time `t`, in the world.
    pub fn joints(&self, t: f32) -> [V; ragdoll::JOINTS] {
        let f = self.face(t);
        let mut p = pose(self.way, t);
        // A living arm folds up tighter than a limp one. Shortly before the hands let go the
        // pose becomes one that a falling body can have, or it would twitch at that moment.
        let limp = soft((t - self.beats().let_go) / 0.16 + 1.);
        if limp > 0. {
            let mut j = Joints { p, v: [O; ragdoll::JOINTS] };
            j.settle(0.);
            for (a, b) in p.iter_mut().zip(j.p) {
                *a = a.mix(b, limp);
            }
        }
        // And the joints of a falling body are always those of somebody of ordinary height.
        let size = self.tall + (1. - self.tall) * limp;
        p.map(|q| self.spot + facing(q * size, f))
    }
    /// A point of the scene in the world: to the victim's left, up, and ahead of them.
    pub fn at(&self, q: V) -> V {
        self.spot + facing(q, self.ahead)
    }
}

impl Game {
    /// True while the scene has the player's body.
    pub fn slays(&self) -> bool {
        self.assassin.now.is_some_and(|s| !s.over)
    }
    /// True until the blade is out again: nothing is written across the picture for so long.
    pub fn engrossed(&self) -> bool {
        self.assassin.now.is_some_and(|s| !s.over && s.t < s.beats().out)
    }
    /// How much the arms belong to the scene, 0..1.
    pub fn slaughter(&self) -> f32 {
        self.assassin.now.map_or(0., |s| soft(s.came(0.11)) * soft(s.weight))
    }
    /// The eyes during the scene, blended with where they would be otherwise.
    pub fn slay_eye(&self, usual: V) -> V {
        self.assassin.now.map_or(usual, |s| usual + (s.eye - usual) * (soft(s.came(0.15)) * soft(s.weight)))
    }
    /// What the scene does to the player's head besides that: it is jerked along when two
    /// bodies meet, when the blade goes in and when it comes out again. The neck is a spring.
    pub fn nod_slay(&self) -> Nod {
        let Some(s) = self.assassin.now else { return Nod::NONE };
        let b = s.beats();
        let hit = |at: f32| {
            let t = s.t - at;
            if t <= 0. { 0. } else { (t / 0.018).min(1.) * (-t / 0.060).exp() * (t * 20.).cos() }
        };
        // Which way the blow goes, as the player sees it: to the right, up, ahead.
        let (into, twist) = match s.way {
            Way::Hush => (V(1., 0.1, -0.2), 0.45),
            Way::Through => (V(-0.2, 0.2, 1.), 0.52),
            Way::Kneel => (V(0., -1., 0.4), 0.52),
            Way::Rim => (V(-1., -0.2, 0.3), 0.52),
            Way::Chin => (V(0.1, 1., 0.3), 0.51),
            Way::Seat => (V(-1., -0.1, 0.2), 0.545),
        };
        let kick = match s.way {
            Way::Kneel => hit(0.145),
            Way::Rim => hit(0.60),
            _ => 0.,
        };
        let (grab, stab, turn, out) = (hit(b.touch), hit(b.into - 0.01), hit(twist), hit(b.out));
        let roll = score::flow(keys(s.way, Part::Look), s.t).2.to_radians() * soft(s.came(0.15)) * (1. - soft((s.t - (b.end - RISE)) / RISE));
        let all = Nod {
            up: -0.020 * grab + 0.050 * into.1 * stab - 0.014 * turn + 0.022 * out + 0.030 * kick,
            turn: 0.045 * into.0 * stab + 0.012 * turn - 0.014 * out,
            roll: roll + 0.016 * grab + 0.034 * (into.0 + 0.3) * stab - 0.022 * turn + 0.014 * out - 0.020 * kick,
            shift: V(0.004, -0.014, 0.024) * grab + into * (0.024 * stab) + V(-0.006, 0.008, -0.022) * out + V(0.008, 0.012, -0.028) * kick,
        };
        all.times(soft(s.weight))
    }
    /// Whose last moments somebody's are, for the picture.
    pub fn last(&self, i: usize) -> Option<Last> {
        let r = self.assassin.dead.iter().find(|r| r.who == i)?;
        let now = self.assassin.now.filter(|s| s.victim == i && !s.loose);
        let way = now.map_or(Way::Hush, |s| s.way);
        let fists = now.map_or(O, |s| score::flow(keys(s.way, Part::Fists), s.t));
        Some(Last {
            t: r.t,
            since: r.since,
            twist: r.twist,
            fists: [fists.0, fists.1],
            clings: fists.2,
            way,
            gun: r.gun.map(|(p, yaw)| (p - self.guards[i].b.p, yaw)),
        })
    }

    // --- who, and how --------------------------------------------------------

    /// What stands within a few steps. Everything here asks only about that, but many times,
    /// and to offer the key again in every picture must not cost anything.
    fn close(&self) -> Vec<Block> {
        let mut w = near(&self.w, self.b.p - Y * 2., V(4.8, 3., 4.8), 0.);
        w.extend(self.boxes.iter().map(|b| bounds(b.p, BOX)));
        w
    }
    /// Whoever could be assassinated right now. The display offers it.
    pub fn unsuspecting(&self) -> Option<usize> {
        self.opening().map(|o| o.0)
    }
    /// Somebody who has not noticed anything, within reach, and what there is room for:
    /// each way with the direction the victim will look and the place for the feet.
    fn opening(&self) -> Option<(usize, Vec<(Way, V, V)>)> {
        let busy = self.grab.is_some() || self.carry.is_some() || self.held.is_some() || self.remote.is_some()
            || self.pounce.is_some() || self.haul.is_some() || self.staged() || self.slays()
            || self.mantle.is_some() || self.holding() || self.grapple.out() || self.windup.is_some();
        if busy || !self.b.ground || self.hp <= 0. {
            return None;
        }
        let (e, d) = (self.eye(), self.dir());
        let far = |i: usize| self.guards[i].b.p + Y * 1.2 - e;
        let mut them: Vec<usize> = (0..self.guards.len())
            .filter(|&i| {
                let g = &self.guards[i];
                let to = far(i);
                // The farther away, the closer to where the player looks.
                to.len() < REACH
                    && to.unit().dot(d) > BESIDE + 0.14 * (to.len() - 1.2).max(0.)
                    && g.up()
                    && !g.machine()
                    && !matches!(g.mind, Mind::Combat | Mind::Flee)
                    && (g.alert < 0.85 || g.stun > 0. || self.cloak > 0.)
                    && g.motion.act != Act::Cower
                    && self.limp(i).is_none()
            })
            .collect();
        them.sort_by(|&a, &b| far(a).len().total_cmp(&far(b).len()));
        let w = if them.is_empty() { return None } else { self.close() };
        them.into_iter().find_map(|i| {
            let ways = self.ways(i, &w);
            (!ways.is_empty()).then_some((i, ways))
        })
    }
    /// What there is room for with this one.
    fn ways(&self, i: usize, w: &[Block]) -> Vec<(Way, V, V)> {
        let g = &self.guards[i];
        let to = (g.b.p - self.b.p).flat().unit();
        let face = g.face.flat().unit();
        // Steps between the two are fine as long as the hands still meet.
        if (g.b.p.1 - self.b.p.1).abs() > 0.75 || !clear(w, self.eye(), g.b.p + Y * 1.25) {
            return Vec::new();
        }
        let behind = face.dot(to) > -0.17;
        // A plate in front and a field in front stop the blade there, as always.
        if !behind && (g.role == Role::Enforcer && g.stun <= 0. || g.role == Role::Protector && g.bare <= 0. && g.stun <= 0.) {
            return Vec::new();
        }
        let heavy = matches!(g.role, Role::Enforcer | Role::Warden);
        let kinds: &[Way] = match (g.seated > 0.5, behind, heavy) {
            (true, true, _) => &[Way::Seat],
            (true, false, _) => &[],
            (_, false, _) => &[Way::Chin],
            (_, _, true) => &[Way::Rim, Way::Kneel],
            _ => &[Way::Hush, Way::Through, Way::Kneel],
        };
        let size = tall(g.look);
        kinds
            .iter()
            .filter_map(|&way| {
                // From behind they stay the way they stand, if that is possible. A hand on
                // the shoulder turns them a bit when the player comes from the side.
                let off = cross(face, to).1.atan2(face.dot(to));
                let shares: &[f32] = if way == Way::Seat { &[0.] } else { &[0., 0.35, 0.7, 1.] };
                shares.iter().find_map(|k| {
                    let ahead = if way == Way::Chin { to * -1. } else { veer(face, off * k) };
                    // The hands turn them a little, so that one sees what happens.
                    let ahead = veer(ahead, beats(way).swivel.to_radians());
                    let stand = self.footing(w, g.b.p + facing(beats(way).stand * size, ahead))?;
                    let room = beats(way).room * size;
                    let chest = g.b.p + Y * 1.1;
                    let open = clear(w, chest, chest + ahead * room) && clear(w, g.b.p + Y * 0.5, g.b.p + Y * 0.5 + ahead * room);
                    (open || way == Way::Seat).then_some((way, ahead, stand))
                })
            })
            .collect()
    }
    /// Can the player glide to `goal`? Where are the feet then?
    fn footing(&self, w: &[Block], goal: V) -> Option<V> {
        let from = self.b.p;
        // Up as far as one steps while walking, down as far as nobody has to jump.
        let ground = |p: V| Some(from.1 + 0.6 - below(w, V(p.0, from.1 + 0.6, p.2), 1.4)).filter(|y| (from.1 - 0.72..from.1 + 0.46).contains(y));
        // Floor all the way. Only whoever stands on the very edge, for example after climbing
        // up behind somebody, has the middle of the body beyond it at first.
        let mut at = from;
        for k in 1..=8 {
            let p = from.mix(goal, k as f32 * 0.125);
            match ground(p) {
                Some(y) => at = V(p.0, y, p.2),
                None if k < 8 && (p - from).flat().len() < EDGE => {}
                None => return None,
            }
        }
        let body = bounds(at + Y * 0.05, V(0.23, 0.84, 0.23));
        if w.iter().any(|b| b.overlaps(body)) {
            return None;
        }
        // And nothing in the way: no rail, no door leaf, no table.
        let high = at.1.max(from.1);
        let free = [0.42, 0.95, 1.5].iter().all(|h| {
            let level = |p: V| V(p.0, high + h, p.2);
            clear(w, level(from), level(at))
        });
        free.then_some(at)
    }

    /// BLADE was pressed. Tells whether it became an assassination.
    pub fn assassinate(&mut self) -> bool {
        let Some((i, ways)) = self.opening() else { return false };
        // The one that was not seen for the longest time, or sometimes the next best. Never
        // the same as just now unless there is nothing else.
        let last = &self.assassin.last;
        let since = |w: Way| last.iter().position(|l| *l == w).unwrap_or(99);
        let mut ways = ways;
        ways.sort_by_key(|w| std::cmp::Reverse(since(w.0)));
        let luck = |k: u32| chance(self.beat.wrapping_mul(13).wrapping_add(k));
        let second = ways.len() > 2 && since(ways[1].0) > 0 && luck(1) < 0.35;
        let (way, ahead, stand) = ways[second as usize];
        let pace = 0.96 + 0.09 * luck(2);
        self.slay(i, way, ahead, stand, pace);
        true
    }
    /// The same in a certain way, for the pictures. Nothing happens without room for it.
    pub fn assassinate_by(&mut self, way: Way) -> bool {
        let found = self.opening().and_then(|(i, ways)| Some((i, ways.into_iter().find(|w| w.0 == way)?)));
        if let Some((i, (way, ahead, stand))) = found {
            self.slay(i, way, ahead, stand, 1.);
        }
        found.is_some()
    }
    /// The rules of it, all at once, and the start of the scene.
    pub fn slay(&mut self, i: usize, way: Way, ahead: V, stand: V, pace: f32) {
        self.assassin.last.retain(|w| *w != way);
        self.assassin.last.insert(0, way);
        let eye = self.eye();
        self.slash = 0.34;
        self.cool = 0.4;
        self.menace = 8.;
        (self.block, self.aim) = (false, false);
        self.slide = 0.;
        // As loud as an ordinary cut.
        self.noise.push((eye, 3.));
        if self.cloak > 0. && !self.has(Upgrade::VeilStrike) {
            self.cloak = self.cloak.min(1.5);
        }
        let g = &self.guards[i];
        let face = g.face.flat().unit();
        let size = tall(g.look);
        // A long way is a lunge, not a jump: it takes its time before the hands begin.
        let glide = (stand - self.b.p).flat().len();
        let arrive = (0.09 + 0.055 * glide).clamp(0.12, 0.18);
        let wait = ((glide - 1.4) * 0.16).max(0.);
        let mut s = Slay {
            victim: i,
            way,
            t: -wait,
            wait,
            pace,
            arrive,
            ahead,
            turned: cross(ahead, face).1.atan2(ahead.dot(face)),
            spot: g.b.p,
            tall: size,
            from: self.b.p,
            stand,
            view: V(self.yaw, self.pitch, 0.),
            added: O,
            eye,
            weight: 1.,
            turns: 0.,
            loose: false,
            over: false,
        };
        s.eye = s.at(score::flow(keys(way, Part::Eye), 0.));
        let armed = g.look.armed();
        // The rules: dead at the press of the key, and everything that follows from it.
        self.batter(i, 99, O, true);
        // The body is not down yet. That is heard when it is.
        if let Some(k) = self.sounds.iter().rposition(|c| matches!(c, Cue::Body(_))) {
            self.sounds.remove(k);
        }
        self.report_hit(i, true);
        self.harvest(i);
        // From now on the scene leads the body.
        self.guards[i].seated = 0.;
        self.go_limp(i, Joints { p: s.joints(0.), v: [O; ragdoll::JOINTS] }, None, 1.6);
        if let Some(l) = self.limps.last_mut() {
            l.led = true;
        }
        let umbrella = self.guards[i].motion.umbrella > 0.02;
        let gun = (armed || umbrella).then(|| self.lands(&s, umbrella));
        self.assassin.dead.retain(|r| r.who != i);
        self.assassin.dead.push(Remains { who: i, t: -wait, since: -wait - s.beats().into, twist: 0., gun, knees: false, down: false });
        self.assassin.now = Some(s);
        // A sleeve, at once. The hands are heard when they get there.
        self.sounds.push(Cue::Whoosh);
    }
    /// Where the weapon ends up when the hands open: ahead and a bit to the right, on
    /// whatever is there. An open umbrella flies farther, and out of the picture.
    fn lands(&self, s: &Slay, umbrella: bool) -> (V, f32) {
        let yaw = s.ahead.0.atan2(s.ahead.2);
        let chest = s.spot + Y * 0.9;
        let floor = |q: V| {
            let p = s.at(q);
            let drop = below(&self.w, V(p.0, s.spot.1 + 0.4, p.2), 0.8);
            (drop < 0.8 && clear(&self.w, chest, V(p.0, chest.1, p.2))).then_some(V(p.0, s.spot.1 + 0.4 - drop, p.2))
        };
        if umbrella {
            // Away from the player, wherever they stand, and with room for the canopy.
            let sides: [f32; 4] = if s.way == Way::Chin { [-2.3, 2.3, -1.6, 1.6] } else { [-0.45, 0.5, -1.2, 1.3] };
            for (turn, far) in [1.25f32, 0.7].into_iter().flat_map(|far| sides.map(|t| (t, far))) {
                let out = V(turn.sin(), 0., turn.cos());
                if floor(out * (far + 0.75)).is_some() {
                    if let Some(p) = floor(out * far) {
                        return (p, yaw + turn);
                    }
                }
            }
            return (s.spot, yaw);
        }
        let spots = [V(-0.34, 0., 0.52), V(-0.42, 0., 0.10), V(0.40, 0., 0.30)];
        spots.into_iter().find_map(floor).map_or((s.spot, yaw), |p| (p, yaw + 0.9))
    }

    // --- the scene -----------------------------------------------------------

    /// Glide to the place behind the victim. Runs just before the player's body moves, so
    /// walls and steps count as always.
    pub fn stalk(&mut self, dt: f32) {
        let Some(s) = self.assassin.now.filter(|s| !s.over) else { return };
        let next = Slay { t: s.t + dt * s.pace, ..s };
        let to = (s.from.mix(s.stand, soft(next.came(s.arrive))) - self.b.p).flat();
        let v = to.unit() * (to.len() / dt).min(15.);
        self.b.v = V(v.0, self.b.v.1, v.2);
    }
    /// Everything else, once per step after the characters have moved. `dt` is the player's
    /// own time.
    pub fn slaying(&mut self, dt: f32) {
        self.remain(dt);
        let Some(mut s) = self.assassin.now else { return };
        let before = s.t;
        s.t += dt * s.pace;
        let now = s.t;
        let passed = |at: f32| before < at && now >= at;
        let b = s.beats();
        if !s.loose {
            if s.t < b.let_go {
                self.lead(&s, dt);
            } else {
                // The body takes its next step by itself.
                self.hands_off(&mut s);
            }
        }
        self.strokes(&s, &b, &passed);

        // The view: what the mouse has done since the last step counts a little, and the
        // rest is up to the scene. At the end only the mouse is left of it.
        let moved = V(poise::wrap(self.yaw - s.view.0), self.pitch - s.view.1, 0.);
        let hold = soft(s.came(0.15)) * soft(s.weight);
        let base = V(s.view.0 - s.added.0, s.view.1 - s.added.1, 0.) + moved * (1. - (1. - MOUSE) * hold);
        let look = score::flow(keys(s.way, Part::Look), s.t);
        let goal = (s.ahead.0.atan2(-s.ahead.2) - look.1.to_radians(), look.0.to_radians());
        let rise = soft((s.t - (b.end - RISE)) / RISE);
        // Whoever wants a calm head (HEAD MOVEMENT in the options) is turned only half as
        // far. The hands find the victim all the same.
        let share = hold * (1. - rise) * (0.5 + 0.5 * self.nodding.clamp(0., 1.));
        // From outside, a camera that swings along like a head only loses the two.
        let share = share * if self.third { 0.35 } else { 1. };
        s.added = V(poise::wrap(goal.0 - base.0) * share, (goal.1 - base.1) * share, 0.);
        self.yaw = base.0 + s.added.0;
        self.pitch = (base.1 + s.added.1).clamp(-1.52, 1.52);
        s.view = V(self.yaw, self.pitch, 0.);

        // The eyes, never through a wall.
        let usual = self.b.p + Y * (1.62 - 0.62 * self.low);
        let mut q = score::flow(keys(s.way, Part::Eye), s.t);
        // Whoever stands higher or lower takes half of that along.
        q.1 += (self.b.p.1 - s.spot.1) * 0.5;
        let want = s.at(q);
        let want = want + (usual - want) * rise;
        let chest = self.b.p + Y * (1.2 - 0.5 * self.low);
        let way = want - chest;
        let room = wall(&self.close(), chest, way.unit()) - 0.16;
        s.eye = if room < way.len() { chest + way.unit() * room.max(0.) } else { want };

        if s.t > FREE.max(b.out) {
            s.turns += moved.len();
        }
        if s.over {
            s.weight = (s.weight - dt / FADE).max(0.);
        } else if s.t >= b.end || s.turns > TURNS || !self.b.ground && self.poise.air > 0.25 {
            self.part(&mut s);
        }
        self.assassin.now = (s.weight > 0.).then_some(s);
    }
    /// Move the victim's joints along the tables.
    fn lead(&mut self, s: &Slay, dt: f32) {
        let mut p = s.joints(s.t);
        // The floor is not level everywhere, and there may be a wall ahead.
        let w = self.close();
        let core = p[..5].iter().fold(O, |a, q| a + *q) * 0.2;
        let near: Vec<Block> = near(&w, s.spot, HUMAN, 1.0).into_iter().filter(|b| b.top() > s.spot.1 + 0.12).collect();
        if !near.is_empty() && s.way != Way::Seat {
            for q in &mut p {
                let to = *q - core;
                let room = wall(&near, core, to.unit()) - 0.07;
                if room < to.len() {
                    *q = core + to.unit() * room.max(0.);
                }
            }
        }
        let (i, face) = (s.victim, s.face(s.t));
        let turn = twist(s.way, s.t);
        if let Some(l) = self.limps.iter_mut().find(|l| l.who == i) {
            for (k, q) in p.into_iter().enumerate() {
                l.joints.v[k] = (q - l.joints.p[k]) * (1. / dt.max(1e-4));
                l.joints.p[k] = q;
            }
        }
        self.guards[i].face = face;
        if let Some(r) = self.assassin.dead.iter_mut().find(|r| r.who == i) {
            r.twist = turn;
        }
    }
    /// The hands open. The body goes on falling as it was falling.
    fn hands_off(&mut self, s: &mut Slay) {
        s.loose = true;
        // Whoever has died on a chair stays there until something moves them.
        let stays = s.way == Way::Seat && s.t >= s.beats().let_go;
        if let Some(l) = self.limps.iter_mut().find(|l| l.who == s.victim) {
            (l.led, l.still) = (stays, stays);
        }
        if stays {
            self.bleed_out(s.victim, true);
        }
    }
    /// Give the body back to the player. The picture follows softly.
    fn part(&mut self, s: &mut Slay) {
        if !s.loose {
            self.hands_off(s);
        }
        s.over = true;
        self.cool = 0.;
    }
    /// The player wants to go on: walks, strikes or casts. Tells whether the scene still
    /// says no.
    pub fn intent(&mut self) -> bool {
        let Some(mut s) = self.assassin.now.filter(|s| !s.over) else { return false };
        if s.t < FREE.max(s.beats().out) {
            return true;
        }
        self.part(&mut s);
        self.assassin.now = Some(s);
        false
    }
    /// What is heard and what bleeds, each at its moment.
    fn strokes(&mut self, s: &Slay, b: &score::Beats, passed: &dyn Fn(f32) -> bool) {
        for (at, cue) in noises(s.way) {
            if passed(*at) {
                self.sounds.push(match cue {
                    Cue::Muffle(_) => Cue::Muffle(chatter::woman(self.guards[s.victim].look)),
                    c => *c,
                });
            }
        }
        if passed(b.into) {
            // From now on there is blood on the steel, until the next cut flings it off.
            let p = &mut self.poise;
            (p.cuts.now.met, p.cuts.wet, p.cuts.blood) = (cuts::Met::Flesh, true, 1.);
            p.swing = p.swing.clamp(1., 2.);
        }
        let all = gushes(s.way);
        for (k, (_, place, way)) in all.iter().enumerate().filter(|(_, g)| passed(g.0)) {
            // Opened just now, or is it the heart, or the blade on its way out?
            let opened = all[..k].iter().all(|g| g.1 != *place);
            let j = self.limp(s.victim).map_or_else(|| s.joints(s.t), |l| l.joints.p);
            self.open_vein(s.victim, &j, s.ahead, *place, facing(*way, s.ahead), opened);
        }
    }
    /// The dead, for as long as they lie there: their heads stay turned, and their weapons
    /// where they fell.
    fn remain(&mut self, dt: f32) {
        let (mut heard, mut lying) = (Vec::new(), Vec::new());
        let (limps, carry, people) = (&self.limps, self.carry, &mut self.guards);
        self.assassin.dead.retain_mut(|r| {
            let Some(l) = limps.iter().find(|l| l.who == r.who).filter(|_| carry != Some(r.who)) else {
                people[r.who].motion.umbrella = 0.;
                return false;
            };
            r.t += dt;
            r.since += dt;
            let g = &people[r.who];
            if let Some((p, _)) = r.gun {
                let (lands, cue) = if g.motion.umbrella > 0.02 { (FLIES, Cue::Canopy(p)) } else { (LANDS, Cue::Gear(p)) };
                if r.t >= lands && r.t - dt < lands {
                    heard.push(cue);
                }
            }
            let (j, low) = (&l.joints, l.joints.lowest());
            if !r.knees && j.p[KNEE].1.min(j.p[KNEE + 1].1) - low < 0.13 {
                r.knees = true;
                heard.push(Cue::Knees(j.p[KNEE]));
            }
            if !r.down && !l.led && j.core().1 - low < 0.30 {
                (r.down, r.knees) = (true, true);
                let heavy = matches!(g.role, Role::Enforcer | Role::Warden);
                heard.push(if heavy { Cue::Slam(j.core(), 0.35) } else { Cue::Body(j.core()) });
                lying.push(r.who);
            }
            true
        });
        self.sounds.extend(heard);
        for i in lying {
            self.bleed_out(i, false);
        }
    }
}

impl Game {
    /// Break the scene off, whatever it was doing. The body falls from where it is.
    pub fn break_off(&mut self) {
        if let Some(mut s) = self.assassin.now.take() {
            if !s.loose {
                self.hands_off(&mut s);
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;
    pub const ALL: [Way; 6] = [Way::Hush, Way::Through, Way::Kneel, Way::Rim, Way::Chin, Way::Seat];

    /// A guard on a wide floor who looks north and thinks of nothing, and the player that far
    /// behind them. A second one stands far away and looks elsewhere.
    pub fn behind(far: f32) -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.w = vec![Block::new(V(0., -0.5, 0.), V(30., 0.5, 30.))];
        g.boxes.clear();
        g.doors.clear();
        g.lifts.clear();
        g.slings.clear();
        g.guards.retain(|b| b.role == Role::Guard);
        g.guards.truncate(2);
        for b in &mut g.guards {
            b.b = body(V(25., 0., 25.));
            b.face = Z;
            b.wait = 99.;
        }
        g.b = body(O);
        (g.yaw, g.pitch) = (0., 0.);
        run(&mut g, 0.1, &[]);
        victim(&mut g, far);
        g.sounds.clear();
        g
    }
    /// Somebody new in the same place.
    fn victim(g: &mut Game, far: f32) {
        g.break_off();
        g.limps.clear();
        let b = &mut g.guards[0];
        (b.hp, b.alert, b.mind) = (1, 0., Mind::Routine);
        (b.b, b.face) = (body(g.b.p - Z * far), Z * -1.);
        b.motion = Default::default();
        g.cool = 0.;
    }
    fn run(g: &mut Game, seconds: f32, keys: &[usize]) {
        let mut down = [0; 512];
        keys.iter().for_each(|&k| down[k] = 1);
        for _ in 0..(seconds / DT).round() as i32 {
            g.tick(DT, &down);
        }
    }
    /// The same in a certain way: heavy armour for the blade under the helmet, a face that
    /// looks here for the one under the chin, and a chair.
    pub fn taken(way: Way) -> Game {
        let mut g = behind(1.3);
        match way {
            Way::Rim => (g.guards[0].role, g.guards[0].look) = (Role::Warden, Look::Enforcer),
            Way::Chin => g.guards[0].face = Z,
            Way::Seat => g.guards[0].seated = 1.,
            _ => {}
        }
        assert!(g.assassinate_by(way), "{way:?}");
        g
    }

    #[test]
    fn a_cut_from_behind_that_nobody_expects_is_an_assassination() {
        let mut g = behind(1.6);
        assert_eq!(g.unsuspecting(), Some(0));
        let (kills, noise) = (g.tally.kills, g.noise.len());
        g.attack(true);
        assert!(g.slays() && g.guards[0].hp <= 0 && g.tally.kills == kills + 1 && g.msg == "SILENT KILL");
        // Nobody hears more of it than of a cut.
        let mut cut = behind(1.6);
        let before = cut.noise.len();
        cut.blade_hit(0, Z * -1.);
        let most = |n: &[(V, f32)]| n.iter().map(|n| n.1).fold(3., f32::max);
        assert!(most(&g.noise[noise..]) <= most(&cut.noise[before..]), "{:?}", &g.noise[noise..]);
        run(&mut g, 0.35, &[]);
        let gap = (g.b.p - g.guards[0].b.p).flat().len();
        assert!((0.4..0.8).contains(&gap), "{gap} m between the two");
        assert!(g.guards[1].alert < 0.1);
        // Beyond the reach of the hands it is a cut into the air.
        let mut g = behind(3.6);
        g.attack(true);
        assert!(!g.slays() && g.guards[0].hp > 0);
    }
    #[test]
    fn there_are_three_ways_and_never_the_same_twice_in_a_row() {
        for heavy in [false, true] {
            let mut g = behind(1.4);
            if heavy {
                (g.guards[0].role, g.guards[0].look) = (Role::Warden, Look::Enforcer);
            }
            let mut seen = Vec::new();
            for _ in 0..24 {
                victim(&mut g, 1.4);
                g.attack(true);
                let way = g.assassin.now.unwrap().way;
                assert_ne!(seen.last(), Some(&way), "{seen:?}");
                seen.push(way);
                run(&mut g, 1.7, &[]);
            }
            for way in if heavy { vec![Way::Rim, Way::Kneel] } else { vec![Way::Hush, Way::Through, Way::Kneel] } {
                let n = seen.iter().filter(|w| **w == way).count();
                assert!(n >= 5, "{way:?} only {n} times: {seen:?}");
            }
        }
    }
    #[test]
    fn the_victim_is_dead_at_once_even_if_the_scene_is_broken_off() {
        for way in ALL {
            for after in [0., 0.05, 0.3, 0.6] {
                let mut g = taken(way);
                assert!(g.guards[0].hp <= 0);
                run(&mut g, after, &[]);
                g.break_off();
                run(&mut g, 2.5, &[]);
                assert!(!g.slays() && g.slaughter() == 0. && g.guards[0].hp <= 0);
                let l = g.limp(0).unwrap();
                assert!(!l.led && l.joints.core().1 < 0.5, "{way:?} broken off after {after} s: still at {}", l.joints.core().1);
            }
        }
    }
    #[test]
    fn whoever_has_noticed_is_fought_the_ordinary_way() {
        let mut g = behind(1.4);
        (g.guards[0].mind, g.guards[0].alert, g.guards[0].known) = (Mind::Combat, 1., g.b.p);
        assert_eq!(g.unsuspecting(), None);
        g.sounds.clear();
        g.attack(true);
        assert!(!g.slays() && g.slash > 0. && g.sounds.iter().any(|s| matches!(s, Cue::Cut(_))));
        // A machine has no throat.
        let mut g = behind(1.4);
        g.guards[0].role = Role::Drone;
        assert_eq!(g.unsuspecting(), None);
        // Neither with full hands nor in the air.
        let mut g = behind(1.4);
        g.b.ground = false;
        assert_eq!(g.unsuspecting(), None);
    }
    #[test]
    fn no_hand_goes_through_a_wall_and_no_foot_over_an_edge() {
        let wall = |z: f32, high: f32| Block::new(V(0., high * 0.5, z), V(3., high * 0.5, 0.05));
        // A wall, a window sill or a railing between the two, and a gap in the floor.
        for (what, blocks) in [
            ("a wall", vec![wall(-0.8, 3.)]),
            ("a railing", vec![wall(-0.8, 1.05)]),
            ("a gap", vec![]),
        ] {
            let mut g = behind(1.6);
            if blocks.is_empty() {
                g.w = vec![Block::new(V(0., -0.5, 14.7), V(30., 0.5, 15.)), Block::new(V(0., -0.5, -16.4), V(30., 0.5, 15.))];
            }
            g.w.extend(blocks);
            g.sounds.clear();
            g.attack(true);
            assert!(!g.slays(), "{what}");
            run(&mut g, 1., &[]);
            assert!(g.b.p.1 > -0.05 && (g.b.p.2.abs() < 0.3), "{what}: {:?}", g.b.p);
        }
        // Not even for somebody whose toes are over the gap already.
        let mut g = behind(1.6);
        g.w = vec![Block::new(V(0., -0.5, 15.2), V(30., 0.5, 15.)), Block::new(V(0., -0.5, -16.0), V(30., 0.5, 15.))];
        g.attack(true);
        assert!(!g.slays() && g.b.ground);
        // With a wall behind the victim there is still a way that needs no room ahead.
        let mut g = behind(1.4);
        g.w.push(wall(-1.4 - 0.62, 3.));
        g.attack(true);
        assert!(g.slays());
        run(&mut g, 2.5, &[]);
        let l = g.limp(0).unwrap();
        assert!(l.joints.p.iter().all(|p| p.2 > -1.4 - 0.62), "through the wall: {:?}", l.joints.p);
    }
    #[test]
    fn it_works_from_the_very_edge_of_a_roof_and_from_a_crate() {
        // Climbed up behind a guard: the heels are in the air.
        let mut g = behind(1.4);
        g.w = vec![Block::new(V(0., -0.5, -15.2), V(30., 0.5, 15.))];
        run(&mut g, 0.1, &[]);
        assert!(g.b.ground);
        g.attack(true);
        assert!(g.slays());
        run(&mut g, 1.6, &[]);
        assert!(g.b.p.1.abs() < 0.01 && g.b.p.2 < -0.4, "{:?}", g.b.p);
        // More than half a metre above, and the hands meet all the same.
        let mut g = behind(1.5);
        g.w.push(Block::new(V(0., 0.28, 0.), V(0.4, 0.28, 0.4)));
        g.b.p = Y * 0.56;
        run(&mut g, 0.1, &[]);
        assert!(g.b.ground && g.b.p.1 > 0.5);
        g.attack(true);
        assert!(g.slays());
        run(&mut g, 0.36, &[]);
        let eyes = g.eye() - g.limp(0).unwrap().joints.p[ragdoll::HEAD];
        assert!(g.b.p.1 < 0.02 && eyes.len() < 0.9, "{:?} {eyes:?}", g.b.p);
    }
    #[test]
    fn it_ends_by_itself_and_gives_the_body_back() {
        for way in ALL {
            let mut g = taken(way);
            (g.yaw, g.pitch) = (0., 0.);
            run(&mut g, 0.4, &[]);
            assert!(g.slaughter() > 0.99, "{way:?}");
            run(&mut g, 1.4, &[]);
            assert!(g.assassin.now.is_none() && g.slaughter() == 0., "{way:?}");
            // The view is where the mouse had left it, and the eyes are in the head.
            assert!(poise::wrap(g.yaw).abs() < 0.01 && g.pitch.abs() < 0.01, "{way:?}: {} {}", g.yaw, g.pitch);
            assert!((g.eye() - g.b.p - Y * 1.62).len() < 0.05, "{way:?}");
            // And the feet do what they are told.
            let from = g.b.p;
            run(&mut g, 0.5, &[4]);
            assert!((g.b.p - from).len() > 0.8, "{way:?}");
        }
    }
    #[test]
    fn walking_on_ends_it_early_but_not_before_the_blade_is_out() {
        for way in ALL {
            let mut g = taken(way);
            let from = g.assassin.now.unwrap().stand;
            run(&mut g, 0.6, &[4]);
            assert!(g.slays() && (g.b.p - from).flat().len() < 0.05, "{way:?}");
            let out = g.assassin.now.unwrap().beats().out.max(FREE);
            run(&mut g, out - 0.6 + 0.05, &[4]);
            assert!(!g.slays(), "{way:?}");
            // The body goes on falling from where it is.
            run(&mut g, 2.5, &[]);
            assert!(g.limp(0).unwrap().joints.core().1 < 0.45, "{way:?}");
        }
    }
    /// Where the acting ends and the falling begins there must be nothing to see: no part of
    /// the body is ever faster than an arm that is thrown up.
    #[test]
    fn the_body_never_jumps() {
        for way in ALL {
            let mut g = taken(way);
            let mut before = g.limp(0).unwrap().joints.p;
            let mut most = (0f32, 0f32, 0);
            for k in 0..360 {
                run(&mut g, DT, &[]);
                let now = g.limp(0).unwrap().joints.p;
                for j in 0..ragdoll::JOINTS {
                    let v = (now[j] - before[j]).len() / DT;
                    if v > most.0 {
                        most = (v, k as f32 * DT, j);
                    }
                }
                before = now;
            }
            assert!(most.0 < 12., "{way:?}: joint {} at {:.2} s with {:.1} m/s", most.2, most.1, most.0);
        }
    }
    #[test]
    fn a_save_in_the_middle_goes_on_the_same_way() {
        for way in ALL {
            for after in [0.1, 0.45, 0.9] {
                let mut a = taken(way);
                run(&mut a, after, &[]);
                a.sounds.clear();
                let mut bytes = Vec::new();
                a.put(&mut bytes);
                let mut b = Game::get(&mut &bytes[..]).unwrap();
                run(&mut a, 1.5, &[]);
                run(&mut b, 1.5, &[]);
                let (p, q) = (a.limp(0).unwrap().joints.p, b.limp(0).unwrap().joints.p);
                let far = p.iter().zip(&q).map(|(p, q)| (*p - *q).len()).fold(0., f32::max);
                assert!(far < 1e-3 && (a.b.p - b.b.p).len() < 1e-4 && (a.yaw - b.yaw).abs() < 1e-4, "{way:?} after {after}: {far} m apart");
                assert!(a.assassin.now.is_none() && b.assassin.now.is_none());
            }
        }
    }
    #[test]
    fn whoever_is_taken_on_a_chair_stays_on_it() {
        let mut g = taken(Way::Seat);
        run(&mut g, 4., &[]);
        let core = g.limp(0).unwrap().joints.core().1;
        assert!((0.4..0.9).contains(&core), "{core}");
    }
    /// Knees, weapon and body are heard, each of them once, and nothing is heard of the scene
    /// before the hands are there.
    #[test]
    fn every_blow_is_heard_once_and_in_its_order() {
        for way in ALL {
            let mut g = taken(way);
            let mut heard = Vec::new();
            for k in 0..400 {
                g.sounds.clear();
                run(&mut g, DT, &[]);
                heard.extend(g.sounds.iter().map(|c| (k as f32 * DT, *c)));
            }
            let when = |f: fn(&Cue) -> bool| heard.iter().filter(|h| f(&h.1)).map(|h| h.0).collect::<Vec<_>>();
            let hands = when(|c| matches!(c, Cue::Seize | Cue::Muffle(_)));
            let blade = when(|c| matches!(c, Cue::Plunge | Cue::Slit));
            let down = when(|c| matches!(c, Cue::Body(_) | Cue::Slam(..)));
            assert!(hands.len() == 1 && hands[0] < 0.12, "{way:?}: {heard:?}");
            assert!((0.28..0.42).contains(&blade[0]), "{way:?}: {heard:?}");
            assert_eq!(down.len(), (way != Way::Seat) as usize, "{way:?}: {heard:?}");
            assert_eq!(when(|c| matches!(c, Cue::Gear(_))).len(), 1, "{way:?}: {heard:?}");
        }
    }

    #[test]
    fn it_bleeds_after_the_blade_and_never_into_the_players_eyes() {
        for way in ALL {
            let mut g = taken(way);
            let (into, mut most, mut near) = (beats(way).into, 0, f32::MAX);
            for k in 1..160 {
                run(&mut g, DT, &[]);
                assert!(g.spurts.is_empty() || k as f32 * DT >= into, "{way:?} bleeds before the blade is in");
                most = most.max(g.spurts.len());
                // Seen from the eyes, a drop closer than a hand is a red curtain.
                near = g.spurts.iter().map(|s| (s.p - g.eye()).len()).fold(near, f32::min);
            }
            assert!(most > 30 && near > 0.18, "{way:?}: {most} drops, the nearest {near} m from the eyes");
            // One pool, as soon as they are down, and it is under them.
            run(&mut g, 2., &[]);
            let pools: Vec<_> = g.stains.iter().filter(|s| s.kind == stains::Spill::Pool).collect();
            assert!(pools.len() == 1 && (pools[0].p - g.guards[0].b.p).flat().len() < 1.2, "{way:?}: {pools:?}");
        }
    }
    /// Chairs and tables are solid, and a pool inside of one would never be seen.
    #[test]
    fn whoever_dies_at_a_table_leaves_a_pool_beside_the_chair() {
        let l = level();
        for look in [Look::Civilian(5), Look::Civilian(7), Look::Executive(1)] {
            let sits = |c: &&level::Spawn| c.look == look && c.route.len() == 1 && seats::sits(c.route[0].act);
            let k = l.cast.iter().position(|c| sits(&c)).unwrap();
            let seat = l.seats.iter().find(|q| q.post == l.cast[k].route[0].p).unwrap();
            let mut g = Game::new();
            g.menu = false;
            g.guards.truncate(2);
            let floor = V(seat.p.0, seat.post.1 + 0.01, seat.p.2);
            let b = &mut g.guards[1];
            (b.spawn, b.look, b.role) = (k, look, l.cast[k].role);
            (b.b, b.face, b.home, b.seated) = (body(seat.p), seat.face, seat.post, 1.);
            g.b = body(floor - seat.face * 1.3);
            g.yaw = seat.face.0.atan2(-seat.face.2);
            g.cloak = 9.;
            run(&mut g, 0.3, &[]);
            assert!(g.assassinate_by(Way::Seat), "{look:?}");
            run(&mut g, 4., &[]);
            let pool = g.stains.iter().find(|s| s.kind == stains::Spill::Pool).expect("no pool");
            let [left, down, right, up] = pool.edge;
            assert!((left + right) * (down + up) > 0.35 && (pool.p.1 - floor.1).abs() < 0.05, "{look:?}: {pool:?}");
        }
    }
    #[test]
    fn the_shout_behind_the_glove_has_the_right_voice() {
        for (look, high) in [(Look::Guard, false), (Look::Civilian(0), false), (Look::Civilian(1), true), (Look::Executive(1), true), (Look::Scientist(1), true)] {
            let mut g = behind(1.3);
            g.guards[0].look = look;
            assert!(g.assassinate_by(Way::Hush), "{look:?}");
            run(&mut g, 0.2, &[]);
            let shout = g.sounds.iter().find_map(|c| if let Cue::Muffle(h) = c { Some(*h) } else { None });
            assert_eq!(shout, Some(high), "{look:?}");
        }
    }

    /// Stand near everybody in the level, at several distances and from several sides, and press
    /// the key. `dev/test -v everybody_in_the_level`
    #[test]
    #[ignore = "a search, takes a while"]
    fn everybody_in_the_level_can_be_taken() {
        let mut start = Game::new();
        start.menu = false;
        run(&mut start, 0.5, &[]);
        start.sounds.clear();
        let mut bytes = Vec::new();
        start.put(&mut bytes);
        let people: Vec<usize> = (0..start.guards.len()).filter(|&i| start.guards[i].up() && !start.guards[i].machine() && !start.guards[i].dormant).collect();
        let next = std::sync::atomic::AtomicUsize::new(0);
        let found = std::sync::Mutex::new(std::collections::BTreeMap::<String, usize>::new());
        let told = std::sync::Mutex::new(Vec::new());
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| loop {
                    let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(&i) = people.get(k) else { break };
                    if std::env::var("WHO").is_ok_and(|w| !w.split(' ').any(|w| w.parse() == Ok(i))) { continue; }
                    for far in [0.9, 1.6, 2.3] {
                        for turn in [0f32, 40., -40., 80., -80., 180.] {
                            let mut g = Game::get(&mut &bytes[..]).unwrap();
                            let (p, face) = (g.guards[i].b.p, g.guards[i].face.flat().unit());
                            let out = veer(face * -1., turn.to_radians());
                            let w = g.scene();
                            let at = p + out * far;
                            let drop = below(&w, at + Y * 0.6, 1.4);
                            let at = V(at.0, p.1 + 0.6 - drop, at.2);
                            let who = format!("{:?}{}", g.guards[i].role, if g.guards[i].seated > 0.5 { " seated" } else { "" });
                            let side = if turn == 180. { "front" } else if turn == 0. { "behind" } else { "side" };
                            let note = |what: &str| *found.lock().unwrap().entry(format!("{who:18} {side:7} {what}")).or_default() += 1;
                            // Where nobody can stand there is nothing to find out.
                            if drop > 1.3 || w.iter().any(|b| b.overlaps(bounds(at + Y * 0.05, V(0.33, 0.86, 0.33)))) || !clear(&w, at + Y * 1.6, p + Y * 1.2) {
                                continue;
                            }
                            g.b = body(at);
                            g.b.ground = true;
                            let to = p + Y * 1.2 - (at + Y * 1.62);
                            (g.yaw, g.pitch) = (to.0.atan2(-to.2), (to.1 / to.len()).asin());
                            g.cloak = 3.;
                            let Some((who_else, ways)) = g.opening() else {
                                note("no way");
                                if turn != 180. { told.lock().unwrap().push(format!("no way    {who} {i} at {:.1} {:.1} {:.1}  from {far} m, {turn} degrees", p.0, p.1, p.2)); }
                                continue;
                            };
                            if who_else != i {
                                note("somebody else");
                                continue;
                            }
                            for w in &ways {
                                note(&format!("{:?}", w.0));
                            }
                            for (way, ..) in ways {
                                let mut g = Game::get(&mut &bytes[..]).unwrap();
                                g.b = body(at);
                                g.b.ground = true;
                                (g.yaw, g.pitch, g.cloak) = (to.0.atan2(-to.2), (to.1 / to.len()).asin(), 3.);
                                assert!(g.assassinate_by(way));
                                let mut bad = String::new();
                                for t in 0..230 {
                                    run(&mut g, DT, &[]);
                                    let w = g.scene();
                                    let eye = g.eye();
                                    if !clear(&w, g.b.p + Y * 1.1, eye) && bad.is_empty() {
                                        bad = format!("eye behind something at {:.2} s", t as f32 * DT);
                                    }
                                    if (g.b.p.1 - at.1).abs() > 0.8 && bad.is_empty() {
                                        bad = format!("fell to {:.2} at {:.2} s", g.b.p.1, t as f32 * DT);
                                    }
                                }
                                let w = g.scene();
                                if w.iter().any(|b| b.overlaps(bounds(g.b.p + Y * 0.06, V(0.2, 0.8, 0.2)))) && bad.is_empty() {
                                    bad = "stuck in something".into();
                                }
                                if let Some(l) = g.limp(i) {
                                    if l.joints.buried(&w) && bad.is_empty() {
                                        bad = "the body is in something".into();
                                    }
                                }
                                if g.assassin.now.is_some() && bad.is_empty() {
                                    bad = "never ended".into();
                                }
                                if !bad.is_empty() {
                                    note(&format!("BAD {way:?}"));
                                    told.lock().unwrap().push(format!("{bad}   {who} {i} {way:?} at {:.1} {:.1} {:.1}  from {far} m, {turn} degrees", p.0, p.1, p.2));
                                }
                            }
                        }
                    }
                });
            }
        });
        for (what, n) in found.lock().unwrap().iter() {
            println!("{n:5}  {what}");
        }
        let told = told.lock().unwrap();
        println!("{} remarks", told.len());
        for t in told.iter().take(60) {
            println!("{t}");
        }
    }
}

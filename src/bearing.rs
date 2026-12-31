//! Hands on the weapon, and what mood does to a back: drill.rs laid over the recordings.
//!
//! The recordings know walking and waiting, but nobody in them carries anything. So the weapon
//! has a place of its own here, near the chest and yet not glued to it: it sways, it lags, it
//! kicks, it comes up. Then both arms are bent until the hands lie on it, wherever it is.
//!
//! Two steps. [`before`] turns back, neck and head while a body is still a list of angles.
//! [`arms`] works with the finished joints: knees, weapon, hands.
use super::*;
use crate::drill::{luck, Drill, NURSED};

/// Where a weapon rests: the pistol grip against the shape of an upright person, in metres, and
/// which way the barrel points. +X is left, +Y up, +Z ahead.
#[derive(Clone, Copy)]
struct Rest {
    grip: V,
    barrel: V,
    /// How far it lies on its side, in radians.
    roll: f32,
    /// What the left hand does: 1 holds the weapon, 0 swings along, -1 lies on the vest.
    left: f32,
}
const fn rest(grip: V, barrel: V, roll: f32, left: f32) -> Rest {
    Rest { grip, barrel, roll, left }
}
/// On the way from post to post. The first one is the way it is held in the recordings too.
const CARRIES: [Rest; 5] = [
    rest(V(-0.13, 1.10, 0.25), V(0.62, -0.42, 0.62), 0., 1.),
    // Across the chest, the muzzle a little up.
    rest(V(-0.17, 1.13, 0.25), V(0.90, 0.20, 0.36), 0.12, 1.),
    // One hand, the muzzle at the floor beside the leg.
    rest(V(-0.25, 1.03, 0.19), V(0.20, -0.94, 0.28), 0.1, 0.),
    // The same with the thumb of the other hand behind a strap of the vest.
    rest(V(-0.21, 1.05, 0.22), V(0.42, -0.86, 0.30), 0.1, -1.),
    // Low, both hands, the arms almost straight.
    rest(V(-0.10, 1.00, 0.27), V(0.46, -0.66, 0.60), 0., 1.),
];
/// Something is wrong: the muzzle comes round to the front.
const READY: Rest = rest(V(-0.12, 1.19, 0.28), V(0.24, -0.34, 0.90), 0., 1.);
/// The stock at the shoulder, the muzzle low, both eyes free.
const LOW: Rest = rest(V(-0.115, 1.325, 0.29), V(0.05, -0.36, 0.93), 0., 1.);
/// Whoever runs holds it across the chest.
const RUN: Rest = rest(V(-0.17, 1.17, 0.26), V(0.84, 0.38, 0.38), 0.15, 1.);
/// A wall right in front: close to the chest, the muzzle at the ceiling.
const TUCKED: Rest = rest(V(-0.17, 1.12, 0.21), V(0.42, 0.88, 0.12), 0.1, 1.);
/// Dazed: it hangs from one hand.
const DAZE: Rest = rest(V(-0.27, 1.02, 0.20), V(0.35, -0.88, 0.32), 0.3, 0.);

/// How far whoever kneels beside somebody goes down, in metres.
const KNEEL: f32 = 0.42;
/// So long somebody carries it one way, in seconds, and so long it takes to change.
const KEEP: f32 = 17.;
const CHANGE: f32 = 1.1;

/// Turn about the left side, the vertical and the way ahead: down, left, over to the right.
fn angles(v: V) -> Quat {
    Quat::yaw(v.1).then(Quat::about(X, v.0)).then(Quat::about(Z, v.2))
}
/// A weapon that points along `barrel`, its top as far up as that allows.
fn along(barrel: V, roll: f32) -> Quat {
    let f = barrel.unit();
    let u = (Y - f * f.dot(Y)).unit();
    let side = V(u.1 * f.2 - u.2 * f.1, u.2 * f.0 - u.0 * f.2, u.0 * f.1 - u.1 * f.0);
    Quat::about(f, roll).then(Quat::from_axes([side, u, f]))
}
/// How the weapon is carried at rest right now: from one way to the other, and how far.
fn carried_now(d: &Drill) -> (Rest, Rest, f32) {
    let t = d.clock / KEEP + luck(d.who, 0, 40);
    let k = t.floor();
    // Three of five times it is the way this person likes best.
    let which = |k: i32| {
        let any = if luck(d.who, k, 41) < 0.55 { luck(d.who, 0, 42) } else { luck(d.who, k, 43) };
        CARRIES[((any * CARRIES.len() as f32) as usize).min(CARRIES.len() - 1)]
    };
    (which(k as i32 - 1), which(k as i32), smooth((t - k) * KEEP / CHANGE))
}

/// See `actor::a_carrier`.
pub(super) fn a_carrier(way: usize) -> (u8, f32) {
    let of = |who: u8, clock: f32| {
        let mut d = Drill::default();
        (d.who, d.clock) = (who, clock);
        let (_, r, t) = carried_now(&d);
        d.clock += 9.;
        let next = carried_now(&d).1;
        t >= 1. && r.grip == CARRIES[way % CARRIES.len()].grip && next.grip == r.grip
    };
    let start = way as u8 * 7 + 1;
    (start..200).flat_map(|who| (0..40).map(move |k| (who, k as f32 * 2.))).find(|&(who, t)| of(who, t)).unwrap_or((start, 0.))
}

/// Acts in which this file decides where the weapon is.
fn carries(act: Act) -> f32 {
    use Act::*;
    matches!(act, Idle | Walk | Run | Sneak | Talk | Alert | Aim) as u8 as f32
}
/// Acts in which a back obeys its owner.
fn upright(act: Act) -> f32 {
    if act == Act::Stagger { 0.8 } else { carries(act).max(matches!(act, Act::Jog | Act::Strike | Act::Repair) as u8 as f32) }
}
/// The share of the act now and of the one before it, 0..1.
fn share(m: &Motion, of: fn(Act) -> f32) -> f32 {
    // Whoever is killed lets go within the time in which droop.rs takes the body over.
    if m.drill.who == 0 {
        return 0.;
    }
    let limp = m.limp.map_or(0., |l| l.share * (1. - l.stand));
    let (a, b) = (of(m.last), of(m.act));
    (a + (b - a) * smooth(m.blend)) * (1. - limp)
}
/// How much the look of drill.rs replaces the glances of habit.rs, 0..1.
pub(super) fn attentive(m: &Motion) -> f32 {
    if m.drill.who == 0 { 0. } else { m.drill.wits.keen.max(m.drill.wits.scan as u8 as f32) }
}

/// Back, neck and head. Returns how much the left hand and the weapon have to do with something
/// else, 0..1: with the radio, the visor, the chamber (habits.nac).
pub(super) fn before(lib: &Library, pose: &mut Pose, m: &Motion, cast: &Role) -> f32 {
    let d = &m.drill;
    let much = share(m, upright);
    if d.who == 0 {
        return 0.;
    }
    let mut busy = 0.;
    if cast.armed {
        // An arm that is not where every armed arm is has left the weapon.
        let usual = &lib.clips[CARRY].frames[0];
        let off = [Bone::L_ARM + 1, Bone::L_ARM + 2, Bone::R_ARM + 1].iter().map(|&b| {
            let dot: f32 = pose.turn[b].0.iter().zip(usual.turn[b].0).map(|(a, b)| a * b).sum();
            1. - dot.abs().min(1.)
        });
        let own = |act, time, mood| {
            let h = lib.habits.as_ref();
            h.and_then(|h| Some(h.pose(h.doing(act, time, mood, m, cast)?).1)).unwrap_or(false) as u8 as f32
        };
        let (a, b) = (own(m.last, m.last_time, m.life.mood[1]), own(m.act, m.time, m.life.mood[0]));
        busy = smooth(off.fold(0., f32::max) / 0.012) * (a + (b - a) * smooth(m.blend));
        // The stance behind a stock, for every pace. The legs go on with what they do.
        let up = smooth((d.raise.at - 1.3) / 1.5) * share(m, carries);
        let sure = |a: Act| (a == Act::Aim) as u8 as f32;
        let up = up * (1. - share(m, sure) * 0.999);
        if up > 0.001 {
            let mut aim = pose.clone();
            aim.carry_upper(&lib.clips[AIM].seconds(m.time));
            for b in Bone::SPINE1..Bone::L_LEG {
                pose.turn[b] = pose.turn[b].mix(aim.turn[b], up);
            }
        }
    }
    if let Some((t, w)) = d.blow() {
        // The blow goes on after the rules are done with it.
        let blow = lib.clips[if cast.armed { STRIKE } else { SLASH }].seconds(t);
        let still = 1. - smooth(m.speed / 0.6);
        let mut top = pose.clone();
        top.carry_upper(&blow);
        *pose = pose.mix(&top.mix(&blow, still), w);
    }
    if much <= 0. {
        return busy;
    }
    let p = &lib.parents;
    // The back: mood, inertia, and its share of the look.
    let nod = d.nod.at();
    let daze = d.daze.at;
    let t = d.clock;
    let reel = V(0.30 + 0.07 * (t * 2.3).sin(), 0.10 * (t * 1.3).sin(), 0.10 * (t * 1.7).sin()) * daze;
    // Whoever is after somebody goes bent forward, which one can see from afar.
    let mood = d.low.at.max(0.) * (1.9 - 1.2 * smooth(d.raise.at - 2.)) + 0.035 * d.raise.at.clamp(0., 2.) * (1. - smooth(d.raise.at - 2.)) + d.fear.at * (0.05 + 0.30 * d.flight.at.clamp(0., 1.)) + 0.10 * d.run.at;
    let nurse = nursing(d);
    let back = V(nod.0 + 0.55 * d.kneel.at.clamp(0., 1.) + mood + d.chest[1].at + 0.13 * nurse, nod.1 + d.chest[0].at, nod.2 - 0.10 * nurse) + reel;
    // Not the lowest bone of the spine: the legs hang from it.
    for (bone, k) in [(Bone::SPINE1, 0.5), (Bone::CHEST, 0.5)] {
        pose.bend(p, bone, angles(back * (k * much)));
    }
    // The head arrives where the eyes want to be, whatever the back does under it.
    let hold = V(-(nod.0 * 0.75 + mood * 0.9), -nod.1 * 0.8, -nod.2 * 0.7);
    let look = V(d.head[1].at - d.chest[1].at, d.head[0].at - d.chest[0].at, 0.);
    // A person tilts the head on the way round.
    // Whoever runs from shots makes themselves small.
    let duck = 0.42 * d.fear.at * d.flight.at.clamp(0., 1.);
    let look = V(look.0.clamp(-0.65, 0.55) + duck, look.1.clamp(-1.05, 1.05), look.1.clamp(-1., 1.) * -0.10) + hold
        + V(0.16 * daze + 0.10 * (t * 5.1).sin() * daze, 0.22 * (t * 3.7).sin() * daze, 0.);
    for (bone, k) in [(Bone::NECK, 0.42), (Bone::HEAD, 0.58)] {
        pose.bend(p, bone, angles(look * (k * much)));
    }
    // An empty hand does not stay closed.
    if cast.armed {
        let open = &lib.clips[IDLE].frames[0];
        let flat = d.sign.at.clamp(0., 1.) * (d.signs == crate::teamwork::Sign::Halt) as u8 as f32;
        let free = (1. - grasp(d)) * (1. - 0.3 * flat);
        for i in Bone::L_ARM + 4..Bone::R_ARM {
            pose.turn[i] = pose.turn[i].mix(open.turn[i], free * 0.75 * share(m, carries) * (1. - busy));
        }
    }
    busy
}
/// How much a hand lies on a wound, 0..1. Never while the weapon is needed.
fn nursing(d: &Drill) -> f32 {
    smooth((d.hurt - 0.35) / 0.35) * smooth((NURSED - d.hurt) / 0.7) * (1. - smooth((d.raise.at - 2.1) / 0.5))
}
/// How much the left hand has to do with the weapon, 0..1.
fn grasp(d: &Drill) -> f32 {
    left(d).max(0.) * (1. - nursing(d))
}
/// The left hand on the way from one carry to the other, see `Rest::left`.
fn left(d: &Drill) -> f32 {
    let (a, b, t) = carried_now(d);
    let calm = a.left + (b.left - a.left) * t;
    let calm = calm * (1. - d.talk.at.clamp(0., 1.));
    let up = calm + (1. - calm) * d.grab.at.max(d.tuck.at).clamp(0., 1.);
    let up = up * (1. - d.sign.at.clamp(0., 1.));
    up + (DAZE.left - up) * d.daze.at.clamp(0., 1.)
}
/// Where the left wrist is for a hand signal, on the unposed chest: the place, the way the fingers
/// point and the thumb.
fn signal(d: &Drill) -> (V, V, V) {
    match d.signs {
        crate::teamwork::Sign::Point => {
            let ((s, c), (down, flat)) = (d.points[0].at.sin_cos(), d.points[1].at.sin_cos());
            let way = V(s * flat, -down, c * flat);
            (V(0.17, 1.41, 0.02) + way * 0.50, way, V(-0.35 * c, 0.9, 0.35 * s))
        }
        // Beside the head, for everybody behind him: stay where you are.
        crate::teamwork::Sign::Halt => (V(0.34, 1.70, 0.14), V(-0.08, 1., 0.10), V(-1., -0.1, 0.25)),
    }
}

impl Body {
    /// Knees, weapon and arms, once the joints are known. `busy` is the answer of [`before`].
    pub(super) fn arms(&self, lib: &Library, bones: &mut [Frame; BONES], m: &Motion, cast: &Role, busy: f32) {
        let d = &m.drill;
        if d.who == 0 {
            return;
        }
        let low = (d.low.at.max(0.) + KNEEL * d.kneel.at.clamp(0., 1.)) * share(m, |a| carries(a) * (a != Act::Aim) as u8 as f32 + 0.5 * (a == Act::Aim) as u8 as f32);
        if low > 0.002 {
            // Lower the body and leave the feet where they are.
            let feet = [Bone::L_LEG, Bone::R_LEG].map(|leg| bones[leg + 2].at);
            bones.iter_mut().for_each(|b| b.at.1 -= low);
            for (leg, foot) in [Bone::L_LEG, Bone::R_LEG].into_iter().zip(feet) {
                stride_to(bones, &self.bind, leg, foot);
            }
        }
        if !cast.armed {
            return self.afraid(bones, m);
        }
        let sway = |f: Frame, w: f32| {
            let (lag, tip) = (d.lag.at(), d.tip.at());
            let q = angles(V(tip.1, tip.0, tip.2) * w);
            Frame { turn: q.then(f.turn), at: f.at + lag * w }
        };
        let w = share(m, carries) * (1. - d.blow().map_or(0., |b| b.1));
        let dazed = share(m, |a| (a == Act::Stagger) as u8 as f32) * d.daze.at;
        let w = w.max(dazed);
        if w <= 0.001 {
            return;
        }
        // The place near the chest. Half of what the chest does is left out: whoever carries
        // something heavy keeps it quiet while the shoulders swing.
        let was = bones[Bone::CHEST].then(self.bind[Bone::CHEST].inverse());
        let quiet = was.turn.mix(Quat::NONE, 0.45);
        let put = |r: Rest| {
            let at = bones[Bone::CHEST].at + quiet.rotate(r.grip - self.bind[Bone::CHEST].at);
            Frame { turn: quiet.then(along(r.barrel, r.roll)), at }
        };
        let shoulder = bones[Bone::R_ARM + 1].at;
        let (yaw, pitch) = (d.muzzle[0].at, d.muzzle[1].at);
        let point = |r: Rest, k: f32| {
            // Swing it around the shoulder until it points where the eyes are.
            let turn = angles(V(pitch, yaw, 0.) * k);
            let f = put(r);
            let turn = turn.then(along(r.barrel, r.roll)).then(f.turn.inverse());
            Frame { turn: turn.then(f.turn), at: shoulder + turn.rotate(f.at - shoulder) }
        };
        let hand = bones[Bone::R_HAND];
        let now = hand.then(lib.grip);
        let (a, b, t) = carried_now(d);
        let mut gun = put(a).mix(put(b), t);
        // From here to there it goes around the belly.
        gun.at = gun.at + Z * (0.05 * (t * std::f32::consts::PI).sin());
        gun = gun.mix(put(RUN), d.run.at.clamp(0., 1.));
        gun = gun.mix(now, busy);
        let up = d.raise.at;
        gun = gun.mix(point(READY, 0.6), smooth(up));
        gun = gun.mix(point(LOW, 1.), smooth(up - 1.));
        gun = gun.mix(put(TUCKED), d.tuck.at.clamp(0., 1.) * (1. - busy));
        if up > 2. {
            // The recorded aim, turned to the target.
            let to = angles(V(pitch, yaw, 0.)).rotate(Z);
            let turn = Quat::arc(now.turn.rotate(Z), to);
            let aim = Frame { turn: turn.then(now.turn), at: shoulder + turn.rotate(now.at - shoulder) };
            gun = gun.mix(aim, smooth(up - 2.));
        }
        gun = gun.mix(put(DAZE), d.daze.at.clamp(0., 1.));
        let gun = sway(gun, 1. - busy);
        let mut gun = now.mix(gun, w);
        // The hands: both have a fixed place on the weapon.
        let usual = self.bones(&lib.parents, &lib.clips[CARRY].frames[0]);
        let fore = usual[Bone::R_HAND].then(lib.grip).inverse().then(usual[Bone::L_ARM + 3]);
        let body = |v: V| was.turn.rotate(v);
        let held = grasp(d);
        // An arm is only so long. What the left one cannot reach comes closer to it.
        let (from, elbow, own) = (bones[Bone::L_ARM + 1].at, bones[Bone::L_ARM + 2].at, bones[Bone::L_ARM + 3]);
        let long = ((elbow - from).len() + (own.at - elbow).len()) * 0.985;
        let to = gun.then(fore).at - from;
        gun.at = gun.at - to.unit() * ((to.len() - long).max(0.) * held * w * (1. - busy));
        self.put_arm(bones, Bone::R_ARM, gun.then(lib.grip.inverse()), body(V(-0.55, -1., -0.35)));
        let mut goal = gun.then(fore);
        let mut out = V(0.5, -1., -0.1);
        if held < 1. {
            let side = left(d).min(0.).abs();
            let swing = (m.cycle * std::f32::consts::TAU).sin() * smooth(m.speed / 1.2);
            // Loose beside the hip, forwards with the other leg.
            let hang = Frame {
                turn: quiet.then(palm(self, Bone::L_ARM, V(-0.04, -0.95, 0.18 + 0.45 * swing), V(-0.55, 0.15 + 0.3 * swing, 0.85))),
                at: bones[Bone::L_ARM + 1].at + V(0.075, -0.52 + 0.03 * swing.abs(), 0.05 + 0.15 * swing),
            };
            let vest = place_on(self, bones, V(0.125, 1.29, 0.185), V(-0.80, 0.42, -0.40), V(-0.35, 0.25, -0.9));
            let wound = place_on(self, bones, V(0.02, 1.13, 0.175), V(-0.93, -0.12, 0.10), V(0.05, 0.9, 0.25));
            let mut free = Frame { turn: hang.turn, at: hang.at }.mix(vest, side);
            // Whoever explains something shows the palm.
            let wave = d.wave.at();
            let says = place_on(self, bones, V(0.25, 1.17, 0.31) + wave, V(-0.30 - 1.5 * wave.0, 0.25 + 1.2 * wave.1, 0.90), V(0.75, 0.62, 0.05 - wave.1));
            free = free.mix(says, d.talk.at.clamp(0., 1.));
            free = free.mix(wound, nursing(d));
            let (at, fingers, thumb) = signal(d);
            free = free.mix(place_on(self, bones, at, fingers, thumb), d.sign.at.clamp(0., 1.));
            goal = free.mix(goal, held);
            // Around the magazine and not through it.
            goal.at = goal.at + Z * (0.06 * (held * std::f32::consts::PI).sin());
            out = V(0.7, -1., -0.35);
        }
        // Whoever has the hand at the radio leaves it there.
        let goal = own.mix(goal, w * (1. - busy));
        self.put_arm(bones, Bone::L_ARM, goal, body(out));
    }
    /// Where the weapon was `time` seconds into an act that is over, for the moment in which it
    /// slips out of the hands.
    pub(super) fn last_held(&self, lib: &Library, m: &Motion, time: f32, cast: &Role) -> Frame {
        let mut pose = lib.act(m.act, time, m, cast, m.life.mood[1]);
        if let Some(gaits) = lib.gaits.as_ref().filter(|_| m.tread.manner > 0) {
            gaits.stride(&mut pose, m, cast);
        }
        let busy = before(lib, &mut pose, m, cast);
        let mut bones = self.bones(&lib.parents, &pose);
        self.arms(lib, &mut bones, m, cast, busy);
        bones[Bone::R_HAND].then(lib.grip)
    }
    /// Bend an arm until its hand is there, elbow towards `out`. The fingers come along.
    pub(super) fn put_arm(&self, bones: &mut [Frame; BONES], arm: usize, goal: Frame, out: V) {
        let hand = arm + 3;
        let was = bones[hand];
        bend(bones, arm + 1, goal.at, out);
        let wrist = Frame { turn: goal.turn, at: bones[hand].at };
        let change = wrist.then(was.inverse());
        bones[hand] = was;
        for bone in &mut bones[hand..arm + 10] {
            *bone = change.then(*bone);
        }
    }
    /// Empty hands of somebody who is afraid: in front of the chest while they stare, over the
    /// head while they run.
    fn afraid(&self, bones: &mut [Frame; BONES], m: &Motion) {
        let d = &m.drill;
        let cowers = share(m, |a| (a == Act::Cower) as u8 as f32);
        let w = d.fear.at.clamp(0., 1.) * share(m, |a| matches!(a, Act::Alert | Act::Idle | Act::Run | Act::Walk) as u8 as f32);
        if w <= 0.01 {
            return;
        }
        // Whoever ducks for good leaves the hands where they are.
        let runs = d.flight.at.clamp(0., 1.).max(smooth(cowers * 3.));
        // Some cover their head with both arms, some with one, and some just run.
        let kind = luck(d.who, 0, 60);
        let first = luck(d.who, 0, 63) < 0.5;
        let tremble = |n: f32| ((d.clock * (23. + n)).sin() + (d.clock * (31. - n)).sin()) * 0.004;
        let was = bones[Bone::CHEST].then(self.bind[Bone::CHEST].inverse());
        let head = bones[Bone::HEAD];
        let above = Frame { turn: head.turn.then(self.bind[Bone::HEAD].turn.inverse()), at: head.at };
        for (arm, x) in [(Bone::L_ARM, 1.), (Bone::R_ARM, -1.)] {
            let covers = if kind < 0.45 || kind < 0.8 && first == (x > 0.) { 1. } else { 0. };
            let step = (m.cycle * std::f32::consts::TAU).sin() * x;
            // The palms towards it, one hand a little ahead of the other.
            let ahead = 0.34 + 0.07 * x * (luck(d.who, 0, 62) - 0.5);
            let shield = was.then(Frame {
                turn: palm(self, arm, V(x * -0.15, 0.95, 0.20), V(x * -0.75, 0.05, 0.6)),
                at: V(x * (0.14 + 0.04 * luck(d.who, 1, 61)), 1.36 + tremble(x) + 0.08 * x * (luck(d.who, 0, 64) - 0.5), ahead),
            });
            // Forearms beside the face, fingers across the crown.
            let over = above.then(Frame {
                turn: palm(self, arm, V(x * -0.62, 0.42, -0.62), V(x * -0.35, -0.55, -0.75)),
                at: V(x * 0.125, 0.135 + 0.015 * step + 0.05 * x * (luck(d.who, 0, 65) - 0.5), 0.05 + 0.04 * x),
            });
            let goal = shield.mix(over, runs);
            // The right hand has the umbrella, as long as there is one.
            let w = if x < 0. { w * (1. - m.umbrella) } else { w };
            let goal = bones[arm + 3].mix(goal, w * (1. - runs * (1. - covers)));
            let out = V(x * 0.8, -0.75, 0.1).mix(V(x * 0.55, -0.5, 0.9), runs);
            self.put_arm(bones, arm, goal, was.turn.rotate(out));
        }
    }
}
/// How a hand is turned whose fingers point along `fingers` and whose thumb is at `thumb`.
pub(super) fn palm(body: &Body, arm: usize, fingers: V, thumb: V) -> Quat {
    let frame = |a: V, t: V| {
        let a = a.unit();
        let t = (t - a * a.dot(t)).unit();
        Quat::from_axes([a, t, V(a.1 * t.2 - a.2 * t.1, a.2 * t.0 - a.0 * t.2, a.0 * t.1 - a.1 * t.0)])
    };
    let at = |k: usize| body.bind[arm + k].at;
    // Finger2 is the middle one and Finger1 the index, see BONES in tools/actor_rig.py.
    let bind = frame(at(8) - at(3), at(6) - at(8));
    frame(fingers, thumb).then(bind.inverse()).then(body.bind[arm + 3].turn)
}
/// The left wrist at a place of the unposed chest.
fn place_on(body: &Body, bones: &[Frame; BONES], at: V, fingers: V, thumb: V) -> Frame {
    let was = bones[Bone::CHEST].then(body.bind[Bone::CHEST].inverse());
    was.then(Frame { turn: palm(body, Bone::L_ARM, fingers, thumb), at })
}

#[cfg(test)]
mod tests {
    use super::super::tests::{each, library};
    use super::*;
    use crate::drill::{Mood, Wits};

    const DT: f32 = 1. / 120.;
    const MOODS: [Mood; 6] = [Mood::Calm, Mood::Wary, Mood::Check, Mood::Seek, Mood::Hunt, Mood::Fight];

    /// What somebody would do in this mood, standing or on the way.
    fn act_for(mood: Mood, moving: bool) -> (Act, f32) {
        match mood {
            Mood::Hunt if moving => (Act::Run, 4.2),
            _ if moving => (Act::Walk, 1.4),
            Mood::Calm => (Act::Idle, 0.),
            Mood::Fight => (Act::Aim, 0.),
            _ => (Act::Alert, 0.),
        }
    }
    fn posed(lib: &Library, body: &Body, m: &Motion, role: &Role) -> ([Frame; BONES], f32) {
        let mut pose = lib.pose(m, role);
        let busy = before(lib, &mut pose, m, role);
        let mut bones = body.bones(&lib.parents, &pose);
        body.arms(lib, &mut bones, m, role, busy);
        (bones, busy)
    }
    /// The length of the way from the left wrist to where it belongs on the weapon.
    fn gap(lib: &Library, body: &Body, bones: &[Frame; BONES]) -> f32 {
        let usual = body.bones(&lib.parents, &lib.clips[CARRY].frames[0]);
        let fore = usual[Bone::R_HAND].then(lib.grip).inverse().then(usual[Bone::L_ARM + 3]);
        (bones[Bone::R_HAND].then(lib.grip).then(fore).at - bones[Bone::L_ARM + 3].at).len()
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn both_hands_stay_on_the_weapon_in_every_mood() {
        let lib = library();
        each(|look, role, _, body| {
            if !role.armed {
                return;
            }
            for (mood, moving, who) in MOODS.iter().flat_map(|&m| [false, true].into_iter().flat_map(move |w| (1..5).map(move |who| (m, w, who)))) {
                let (act, speed) = act_for(mood, moving);
                let w = Wits { mood, scan: mood >= Mood::Check && mood != Mood::Fight, look: Some(V(0.5, 0.2, 1.)), keen: 0.6, windup: 0.45, ..Wits::default() };
                let mut m = Motion { act, last: act, blend: 1., drill: Drill::of(who, w), ..Motion::default() };
                for k in 0..720 {
                    m.advance(Z * (speed * DT), Z, DT);
                    if mood == Mood::Fight && k % 130 == 100 {
                        m.drill.fired(1.6);
                    }
                    if k % 12 != 0 || grasp(&m.drill) < 0.999 {
                        continue;
                    }
                    let (bones, _) = posed(&lib, body, &m, role);
                    let off = gap(&lib, body, &bones);
                    assert!(off < 0.06, "{look:?} {mood:?} {act:?}, number {who}, step {k}: {off} m");
                }
            }
        });
    }

    /// Whatever goes on in somebody, from one step to the next a hand moves as fast as a hand can.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn no_hand_of_a_guard_ever_jumps() {
        let mut lib = library();
        lib.habits = assets::find("habits.nac").and_then(|b| habit::Habits::read(&b).ok());
        each(|look, role, _, body| {
            if look != Look::Guard && look != Look::Civilian(0) {
                return;
            }
            for who in 1..9 {
                let mut m = Motion { blend: 1., drill: Drill::of(who, Wits::default()), life: motion::Life { who, ..Default::default() }, ..Motion::default() };
                let mut last: Option<[V; 2]> = None;
                let mut speed = 0.;
                for k in 0..120 * 40 {
                    let l = |n| luck(who, k / 70, n);
                    if k % 70 == 0 {
                        let mood = MOODS[(l(1) * 5.99) as usize];
                        let (act, fast) = act_for(mood, l(2) < 0.5);
                        speed = fast;
                        let fear = (!role.armed && l(3) < 0.5) as u8 as f32;
                        let mood = if role.armed { mood } else { Mood::Calm };
                        m.drill.told(Wits { mood, fear, scan: l(4) < 0.5, look: Some(V(l(5) - 0.5, l(6) * 0.4 - 0.2, 0.6)), keen: l(7), windup: 0.45, ..Wits::default() });
                        m.set(act);
                    }
                    m.advance(Z * (speed * DT), Z, DT);
                    let (bones, _) = posed(&lib, body, &m, role);
                    let now = [Bone::L_ARM + 3, Bone::R_HAND].map(|b| bones[b].at);
                    if let Some(last) = last {
                        let far = (now[0] - last[0]).len().max((now[1] - last[1]).len());
                        assert!(far < 0.10, "{look:?} {who}, step {k}, {:?} after {:?} for {:.2} s: {far} m", m.act, m.last, m.time);
                    }
                    last = Some(now);
                }
            }
        });
    }
}

//! Tests for both hands at once.
//!
//! The clips of the right and the left arm come from different files, and each file has
//! its own tests. Here somebody mashes all keys in no particular order for minutes, and
//! after every picture we ask: did a hand jump? Is a wrist bent farther than a wrist can?
use super::*;
use arms::{LEFT, RIGHT};
use tests::{hero, street};

const DT: f32 = 1. / 120.;
const W: usize = 26;
const SPACE: usize = 44;
const SHIFT: usize = 225;
const CTRL: usize = 224;

/// Both hands as they are drawn, seen from the eye: +X is left, +Y up, +Z ahead.
#[derive(Clone, Copy)]
struct Seen {
    /// The frame of the left and the right hand.
    hand: [Frame; 2],
    /// Tip of an index finger, tip of the blade.
    tips: [V; 2],
    /// How far each hand is bent from the line of its forearm, in degrees.
    bent: [f32; 2],
}

/// Turns a direction in the world into one in the picture.
fn view(g: &Game) -> Quat {
    Quat::yaw(g.dir().0.atan2(g.dir().2)).then(Quat::about(X, -g.pitch)).inverse()
}

fn seen(g: &Game, f: &Figure, arms: &arms::Arms) -> Seen {
    let bind = &arms.body.bind;
    let view = view(g);
    let eye = g.eye();
    let bone = |b: usize| {
        let m = &f.palette[b * 3..];
        let row = |i: usize| V(m[i][0], m[i][1], m[i][2]);
        // The palette holds the turn away from the bind pose, row by row.
        let turn = Quat::from_axes([V(row(0).0, row(1).0, row(2).0), V(row(0).1, row(1).1, row(2).1), V(row(0).2, row(1).2, row(2).2)]);
        let p = bind[b].at;
        let at = V(row(0).dot(p) + m[0][3], row(1).dot(p) + m[1][3], row(2).dot(p) + m[2][3]);
        Frame { turn: view.then(turn).then(bind[b].turn), at: view.rotate(at - eye) }
    };
    let hand = [bone(LEFT + 3), bone(RIGHT + 3)];
    let bent = [LEFT, RIGHT].map(|arm| {
        let rest = (bind[arm + 8].at - bind[arm + 3].at).unit();
        let k = (arm == RIGHT) as usize;
        let along = hand[k].turn.then(bind[arm + 3].turn.inverse()).rotate(rest);
        (hand[k].at - bone(arm + 2).at).unit().dot(along).clamp(-1., 1.).acos().to_degrees()
    });
    let b = &f.blade;
    let tip = V(b[12], b[13], b[14]) + V(b[4], b[5], b[6]) * 0.6;
    Seen { hand, tips: [bone(LEFT + 6).at, view.rotate(tip - eye)], bent }
}

/// Numbers without a pattern, always the same.
struct Luck(u32);
impl Luck {
    fn next(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 12) % n
    }
}

/// Somebody mashes the keys. `look` gets the last three pictures, the last one first, and
/// what was pressed when.
fn mash(rounds: std::ops::Range<u32>, mut look: impl FnMut(&Game, [Seen; 3], &dyn Fn() -> String)) {
    let (hero, _) = hero();
    let arms = hero.arms.as_ref().unwrap();
    for round in rounds {
        let mut luck = Luck(round * 7919 + 17);
        let mut g = street();
        g.owned.iter_mut().for_each(|o| *o = false);
        let mut f = Figure::default();
        let mut keys: Vec<usize> = vec![];
        let (mut next, mut burn, mut arc) = (30, 0, 0f32);
        let mut story: Vec<(i32, String)> = Vec::new();
        let mut last: [Option<Seen>; 2] = [None; 2];
        for i in 0..1500 {
            g.energy = 100.;
            g.cloak = 9.;
            if i == next {
                next += 6 + luck.next(70) as i32;
                let what = luck.next(17);
                let mut say = |s: &str| story.push((i, s.to_string()));
                match what {
                    0..=2 => { g.key(9); say("cut") }
                    3 | 4 => { g.fire(); say("shot") }
                    5 => { g.poise.casts(0, false); g.aim = false; say("glitch") }
                    6 => { g.power(1); say("overclock"); g.slow = 0. }
                    7 => { g.poise.casts(2, false); say("ghostwire") }
                    8 => { g.poise.casts(3, false); say("impulse") }
                    9 => { g.poise.casts(4, false); say("blackout") }
                    10 => { g.aim = !g.aim; say(if g.aim { "aim" } else { "no aim" }) }
                    11 => { let b = !g.block; g.guard_up(b); say(if b { "block" } else { "no block" }) }
                    12 => { g.cycle(1); say("round") }
                    13 => { burn = i + 40; say("arc") }
                    14 => { keys = vec![W, SHIFT]; say("sprint") }
                    15 => { keys = [vec![], vec![W], vec![W, CTRL]][luck.next(3) as usize].clone(); say(&format!("keys {keys:?}")) }
                    _ => { keys.push(SPACE); say("jump") }
                }
            }
            if g.b.p.2 < -10. || g.b.p.len() > 40. { g.b = body(V(0., 0., 20.)); last = [None; 2]; }
            arc += ((i < burn) as u8 as f32 - arc) * 0.1;
            g.arc.on = if arc < 0.01 { 0. } else { arc };
            let mut down = [0; 512];
            keys.iter().for_each(|&k| down[k] = 1);
            g.tick(DT, &down);
            keys.retain(|&k| k != SPACE || i % 20 != 0);
            if i % 2 == 1 { continue }
            hero.raise(arms, &g, g.eye(), &mut f);
            let now = seen(&g, &f, arms);
            if let [Some(a), Some(b)] = last {
                look(&g, [now, b, a], &|| {
                    let last = story.iter().rev().take(4).map(|(k, s)| format!("{s} {:.2}", (i - k) as f32 * DT));
                    format!("round {round} step {i}: {}", last.collect::<Vec<_>>().join(", "))
                });
            }
            last = [last[1], Some(now)];
        }
    }
}

/// How hard hand `n` was thrown out of its way between two pictures, in metres and degrees.
/// None while it strikes, or is thrust at the target and kicks back: then it may whip.
fn jolt(g: &Game, [now, b, a]: &[Seen; 3], n: usize) -> Option<(f32, f32)> {
    if if n == 0 { g.poise.shot < 0.14 } else { g.poise.swing < 0.24 } {
        return None;
    }
    let turned = |x: &Seen, y: &Seen| x.hand[n].turn.inverse().then(y.hand[n].turn).0[3].abs().min(1.).acos().to_degrees() * 2.;
    let way = (now.hand[n].at - b.hand[n].at) - (b.hand[n].at - a.hand[n].at);
    Some((way.len(), (turned(b, now) - turned(a, b)).abs()))
}

/// Whatever is pressed in whatever order, neither hand ever jumps to another place.
/// Nobody takes a bottle in this test. What the right hand holds has its own, below.
#[test]
#[cfg_attr(not(packed), ignore = "needs assets/packed")]
fn no_hand_ever_jumps() {
    mash(0..12, |g, seen, tell| {
        for (n, name) in ["left", "right"].into_iter().enumerate() {
            if let Some((way, turn)) = jolt(g, &seen, n) {
                assert!(way < 0.19 && turn < 60., "{name} hand: {way:.3} m, {turn:.0} degrees, {}", tell());
            }
        }
    });
}

/// `cargo test --release -- --ignored --nocapture where_hands_jump`: the worst moments.
#[test]
#[ignore]
fn where_hands_jump() {
    let mut found: Vec<(f32, String)> = Vec::new();
    let mut bends: Vec<(f32, String)> = Vec::new();
    let mut tips: Vec<(f32, String)> = Vec::new();
    mash(0..60, |g, seen, tell| {
        let [now, b, a] = seen;
        for (n, name) in ["left", "right"].into_iter().enumerate() {
            if let Some((way, turn)) = jolt(g, &seen, n) {
                found.push((way * 100. + turn * 0.12, format!("{name} {way:.3} m {turn:.0} deg  at {:.2?} {}", now.hand[n].at, tell())));
                let flick = ((now.tips[n] - b.tips[n]) - (b.tips[n] - a.tips[n])).len();
                tips.push((flick * 100., format!("{name} tip at {:.2?} {}", now.tips[n], tell())));
            }
            bends.push((now.bent[n], format!("{name} at {:.2?} {}", now.hand[n].at, tell())));
        }
    });
    for list in [&mut found, &mut tips, &mut bends] {
        list.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut told: Vec<String> = Vec::new();
        for (x, s) in list.iter() {
            let key: String = s.split("round").last().unwrap_or("").chars().filter(|c| c.is_alphabetic()).collect::<String>() + &s[..5];
            if !told.contains(&key) {
                println!("{x:6.1}  {s}");
                told.push(key);
            }
            if told.len() > 20 { break }
        }
        println!();
    }
}

/// How far each hand moves while the legs do different things, to compare the two.
/// `cargo test --release -- --ignored --nocapture how_far_hands_move`
#[test]
#[ignore]
fn how_far_hands_move() {
    let (hero, _) = hero();
    let arms = hero.arms.as_ref().unwrap();
    for (name, keys, before, long) in [("idle", &[][..], 1., 4.), ("jog", &[W], 0.6, 1.4), ("sprint", &[W, SHIFT], 0.8, 1.2), ("sneak", &[W, CTRL], 1., 1.6), ("crouch", &[CTRL], 1., 4.)] {
        let mut g = street();
        g.b.p = V(0., 0., 20.);
        tests::hold(&mut g, keys, before, |_| {});
        let mut f = Figure::default();
        let (mut low, mut high) = ([V(9., 9., 9.); 4], [V(-9., -9., -9.); 4]);
        tests::hold(&mut g, keys, long, |g| {
            hero.raise(arms, g, g.eye(), &mut f);
            let s = seen(g, &f, arms);
            for (i, p) in [s.hand[0].at, s.hand[1].at, s.tips[0], s.tips[1]].into_iter().enumerate() {
                low[i] = V(low[i].0.min(p.0), low[i].1.min(p.1), low[i].2.min(p.2));
                high[i] = V(high[i].0.max(p.0), high[i].1.max(p.1), high[i].2.max(p.2));
            }
        });
        let cm = |i: usize| (high[i] - low[i]) * 100.;
        println!("{name:7} left {:5.1?}  right {:5.1?}  finger {:5.1?}  blade tip {:5.1?}", cm(0), cm(1), cm(2), cm(3));
    }
}

/// What is to be seen in the right hand: the blade, a bottle, a can, or nothing.
type Held = (bool, Option<toss::Junk>);

/// That, and some points on it and on the hand (`skin`), as they are drawn and seen from
/// the eye. The first ones are its ends.
fn outline(g: &Game, f: &Figure, skin: &[Vertex]) -> (Held, Vec<V>) {
    let (view, eye, b) = (view(g), g.eye(), &f.blade);
    let place = |m: [V; 4], p: V| view.rotate(m[0] * p.0 + m[1] * p.1 + m[2] * p.2 + m[3] - eye);
    let grip = [0, 4, 8, 12].map(|i| V(b[i], b[i + 1], b[i + 2]));
    let what = (g.wields(), g.grasped().map(|t| t.kind));
    // Along the grip and across it. The middle of a thing is where `in_hand` in pickups.rs has it.
    let ends = match what {
        (_, Some(kind)) => {
            let ((half, r), mid) = (kind.size(), if kind == toss::Junk::Can { 0.005 } else { 0.075 });
            [(half, r), (half, -r), (-half, r), (-half, -r)].map(|(y, r)| V(0., mid + y, r)).to_vec()
        }
        (true, _) => [0.610 - f.folded()[2], 0.428 - f.folded()[1], 0.246, -0.090].map(|y| Y * y).to_vec(),
        _ => vec![],
    };
    let hand = skin.iter().map(|v| {
        let bone = |k: usize| {
            let m = &f.palette[v.joints[k] as usize * 3..];
            place([0, 1, 2, 3].map(|c| V(m[0][c], m[1][c], m[2][c])), V(v.position[0], v.position[1], v.position[2])) * (v.weights[k] as f32 / 255.)
        };
        bone(0) + bone(1) + bone(2) + bone(3)
    });
    (what, ends.iter().map(|p| place(grip, *p)).chain(hand).collect())
}

/// Blade, bottle and can change places below the edge of the picture, whatever the player
/// does meanwhile, and nothing jumps on the way there and back.
#[test]
#[cfg_attr(not(packed), ignore = "needs assets/packed")]
fn the_right_hand_changes_things_out_of_sight() {
    use toss::Junk;
    type Act = fn(&mut Game);
    fn take(g: &mut Game, kind: Junk) {
        let i = g.bits.iter().position(|b| b.kind == kind).unwrap();
        g.grasp(i);
    }
    let (hero, _) = hero();
    let arms = hero.arms.as_ref().unwrap();
    let hand: Vec<usize> = arms::arm_bones::<{ arms::JOINTS }>(RIGHT, 3).collect();
    let mut skin = arms::tests::arms().1;
    skin.retain(|v| (0..4).all(|k| v.weights[k] == 0 || hand.contains(&(v.joints[k] as usize))));
    let skin: Vec<Vertex> = skin.into_iter().step_by(60).collect();
    // Below the lower edge, for a SIZE OF YOUR HANDS in the options.
    let hidden = |p: &V, size: f32| p.2 < 0.03 || p.1 < -p.2 * crate::render::SLOPE as f32 / size;

    let ways: [(&str, &[usize], Act); 7] = [
        ("at rest", &[], |_| {}),
        ("in a fight", &[], |g| g.menace = 9.),
        ("blocking", &[], |g| g.guard_up(true)),
        ("just after a cut", &[], |g| g.key(9)),
        ("sneaking", &[CTRL], |_| {}),
        ("walking", &[W], |_| {}),
        ("sprinting", &[W, SHIFT], |_| {}),
    ];
    let ends: [(&str, Act); 3] = [("another one", |g| take(g, Junk::Can)), ("put down", Game::put_down), ("thrown", |g| g.attack(false))];
    for ((way, keys, begin), (end, act), gap) in ways.into_iter().flat_map(|w| ends.into_iter().flat_map(move |e| (0..60).step_by(5).map(move |gap| (w, e, gap)))) {
        const TAKEN: usize = 90;
        let (mut g, mut f) = (street(), Figure::default());
        g.b.p = V(0., 0., 20.);
        let mut down = [0; 512];
        keys.iter().for_each(|&k| down[k] = 1);
        let mut last: Vec<(Held, Vec<V>)> = Vec::new();
        for i in 0..TAKEN + 150 {
            if i == TAKEN - 12 { begin(&mut g) }
            if i == TAKEN { take(&mut g, Junk::Bottle) }
            if i == TAKEN + gap { act(&mut g) }
            g.tick(DT, &down);
            hero.raise(arms, &g, g.eye(), &mut f);
            let (what, points) = outline(&g, &f, &skin);
            let tell = || format!("{way}, a bottle, {end} {gap} steps later, step {}: {what:?}", i as i32 - TAKEN as i32);
            // Only what is thrown leaves the hand before everybody's eyes.
            let flies = g.poise.tossed < 1.5 * DT;
            if let Some((_, old)) = last.last().filter(|l| l.0 != what && !flies) {
                assert!(old.iter().chain(&points).all(|p| hidden(p, 1.) && hidden(p, 0.7)), "changes in plain sight: {}", tell());
            }
            // One picture is two steps. The end of a cut is still fast by itself: the blade snaps home.
            if let Some((_, old)) = last.iter().rev().nth(1).filter(|l| l.0 == what && g.poise.swing > 0.24) {
                let far = old.iter().zip(&points).filter(|(a, b)| !hidden(a, 1.) || !hidden(b, 1.)).map(|(a, b)| (*a - *b).len()).fold(0., f32::max);
                assert!(far < if g.poise.swing < 0.52 { 0.20 } else { 0.15 }, "{far} m in one picture: {}", tell());
            }
            if gap > 20 && i == TAKEN + 18 {
                assert!(points.iter().all(|p| hidden(p, 1.)), "still there after 0.15 s: {}", tell());
            }
            last.push((what, points));
        }
        assert!(g.poise.hand.down == 0. && last.last().unwrap().0 == (g.held.is_none(), g.held.map(|t| t.kind)), "{way} {end} {gap}");
    }
}

/// Every cut is thrown with the whole arm: the fist itself goes far and the point turns
/// through most of a half circle, all of it within a few pictures. And when the next cut may
/// begin, the blade is still on the side where that one starts.
#[test]
#[cfg_attr(not(packed), ignore = "needs assets/packed")]
fn a_cut_crosses_the_whole_picture_and_waits_where_the_next_one_begins() {
    use crate::cuts::Stroke;
    let (hero, _) = hero();
    let arms = hero.arms.as_ref().unwrap();
    for &stroke in Stroke::ALL {
        let mut g = street();
        g.b.p = V(0., 0., 20.);
        let mut f = Figure::default();
        for _ in 0..60 { g.tick(DT, &[0; 512]) }
        g.cut_as(stroke);
        // Fist and point as the eye sees them: to the left, up, ahead.
        let mut way: Vec<(V, V)> = Vec::new();
        for _ in 0..60 {
            g.tick(DT, &[0; 512]);
            hero.raise(arms, &g, g.eye(), &mut f);
            let points = outline(&g, &f, &[]).1;
            // The fist is around the middle of the grip, between those two.
            way.push((points[3] * 0.73 + points[2] * 0.27, points[0]));
        }
        let at = |t: f32| way[(t / DT) as usize - 1];
        let (from, to) = (at(0.030), at(0.085));
        let far = (to.0 - from.0).len();
        let turned = (from.1 - from.0).unit().dot((to.1 - to.0).unit()).clamp(-1., 1.).acos().to_degrees();
        assert!(far > if stroke == Stroke::Thrust { 0.30 } else { 0.35 }, "{stroke:?}: the fist moves only {far} m");
        assert!(turned > 95. || stroke == Stroke::Thrust, "{stroke:?}: turns only by {turned} degrees");
        let (fist, point) = at(crate::cuts::BEAT);
        match stroke {
            Stroke::Down | Stroke::Sweep | Stroke::Over => assert!(fist.0 > -0.16 && point.0 > 0.2, "{stroke:?}: {fist:?} {point:?}"),
            _ => assert!(fist.0 < -0.20, "{stroke:?}: {fist:?}"),
        }
    }
}

/// Two keys within a tenth of a second, in every position a body can be in.
#[path = "meetings.rs"]
mod meetings;

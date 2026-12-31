//! Somebody without a plan plays for hours: random keys from everywhere, with everything
//! the player can own, and saves in between.
//!
//! Everything goes through the real key table, like in play. After every picture we ask:
//! is every number still a number, is the player in the world and not in a wall, is
//! everybody still there? And from time to time all keys come up: then whatever the
//! hands and feet were busy with has to end by itself.
use super::*;
use cheats::PLACES;
use rehearsal::Rehearsal;

/// Numbers without a pattern, always the same.
struct Luck(u32);
impl Luck {
    fn next(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 10) as usize % n
    }
    fn share(&mut self) -> f32 {
        self.next(10000) as f32 / 10000.
    }
}

const LMB: i32 = keys::MOUSE + 1;
const MMB: i32 = keys::MOUSE + 2;
const RMB: i32 = keys::MOUSE + 3;
/// Keys by their letter, with SDL's numbers for them.
const fn key(c: char) -> i32 {
    c as i32 - 'A' as i32 + 4
}
/// The one key here that has moved once already. Without it nobody ever strikes.
const BLADE: i32 = key('X');
const SPACE: i32 = 44;
const SHIFT: i32 = 225;
const CTRL: i32 = 224;

/// What is wrong with this moment, if anything.
fn wrong(g: &Game) -> Option<String> {
    let bad = |v: V| !(v.0.is_finite() && v.1.is_finite() && v.2.is_finite());
    if bad(g.b.p) || bad(g.b.v) || !g.yaw.is_finite() || !g.pitch.is_finite() {
        return Some(format!("the player is at {:?}, {:?}", g.b.p, g.b.v));
    }
    if bad(g.eye()) || bad(g.dir()) {
        return Some(format!("the eye is at {:?}", g.eye()));
    }
    if !g.hp.is_finite() || !g.energy.is_finite() || g.energy < -30. || g.energy > 101. {
        return Some(format!("hp {} flux {}", g.hp, g.energy));
    }
    // Whoever flew down there for a test and lets go is dead at once, as it should be.
    if !g.cheats.fly && g.hp > 0. && g.b.p.1 < -15. {
        return Some(format!("below the world, and nothing happens: {:?}", g.b.p));
    }
    // Whoever flies through walls for a test may go where they like, and the wheel makes them fast.
    if !g.cheats.fly && (g.b.p.0.abs() > 400. || g.b.p.2.abs() > 400. || g.b.p.1 > 400.) {
        return Some(format!("the player left the world: {:?}", g.b.p));
    }
    if g.guards.len() != level().cast.len() {
        return Some(format!("{} people", g.guards.len()));
    }
    for (i, b) in g.guards.iter().enumerate() {
        if bad(b.b.p) || bad(b.b.v) || bad(b.face) || !b.alert.is_finite() {
            return Some(format!("{i} {:?} {:?} is at {:?}, face {:?}", b.role, b.mind, b.b.p, b.face));
        }
        if b.b.p.1 < -130. && b.hp > 0 && !b.dormant {
            return Some(format!("{i} {:?} {:?} fell out of the world: {:?}", b.role, b.mind, b.b.p));
        }
    }
    if let Some((i, _)) = g.grab.filter(|(i, _)| (g.guards[*i].b.p - g.b.p).len() > 3.5) {
        return Some(format!("a throat held from {:.1} metres away: {i}", (g.guards[i].b.p - g.b.p).len()));
    }
    if !(0. ..=1.).contains(&g.optic) || !(1. ..=8.01).contains(&g.oculus.power()) {
        return Some(format!("the lens is {} out and {:?}", g.optic, g.oculus));
    }
    if g.ammo.iter().any(|n| *n < 0) || g.credits < 0 || g.shards < 0 || g.plans < 0 {
        return Some(format!("rounds {:?} credits {} shards {} plans {}", g.ammo, g.credits, g.shards, g.plans));
    }
    None
}

/// What the hands and feet are busy with. All of it has to end when nobody presses anything.
fn busy(g: &Game) -> Vec<String> {
    let mut out = Vec::new();
    let mut say = |on: bool, what: &str| if on { out.push(what.to_string()) };
    say(g.mantle.is_some(), "mantle");
    say(g.pounce.is_some(), "pounce");
    say(g.haul.is_some(), "haul");
    say(g.finish.is_some() && g.rolling().is_none(), "finish");
    say(g.rolling().is_some(), "roll");
    say(g.assassin.now.is_some(), "assassination");
    say(g.grapple.out() && g.grapple.phase != grapple::Phase::Hang, "line");
    say(g.at_piano(), "piano");
    say(g.at_cabinet() && !g.cabinet.held, "arcade");
    say(g.windup.is_some(), "windup");
    say(g.grab.is_some(), "grab");
    say(g.climber.line.is_some(), "rope");
    say(g.slide > 0., "slide");
    say(g.aim, "aim");
    say(g.trigger.pulled(), "trigger");
    say(g.optic > 0., "lens");
    say(g.arc.lit, "arc");
    say(g.block, "block");
    say(g.guards.iter().any(|b| b.up() && b.mind == Mind::Combat && b.duty.part != teamwork::Part::Free), "team in a fight");
    say(g.guards.iter().any(|b| b.up() && matches!(b.duty.part, teamwork::Part::Watch | teamwork::Part::Wake)), "team on a search");
    say(!g.b.ground && g.climber.on.is_none() && !g.grapple.pulls() && g.remote.is_none(), "air");
    out
}

/// The largest difference between two saved fields, read as numbers.
fn apart(x: &[u8], y: &[u8]) -> f32 {
    if x.len() != y.len() {
        return f32::INFINITY;
    }
    let number = |d: &[u8]| f32::from_le_bytes(d.try_into().unwrap());
    let mut most = 0f32;
    for shift in 0..4 {
        for (a, b) in x[shift.min(x.len())..].chunks_exact(4).zip(y[shift.min(y.len())..].chunks_exact(4)) {
            let (a, b) = (number(a), number(b));
            if a.is_finite() && b.is_finite() && (a.abs().max(b.abs()) > 1e-6) && a.abs().max(b.abs()) < 1e4 {
                most = most.max((a - b).abs());
            }
        }
    }
    most
}

/// What differs between two missions, field by field.
fn differences(a: &Game, b: &Game) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for ((name, x), (_, y)) in a.parts().into_iter().zip(b.parts()) {
        if x == y || name == "sounds" || name == "guards" {
            continue;
        }
        out.push(format!("{name} by {:.5}", apart(&x, &y)));
    }
    for (i, (x, y)) in a.guards.iter().zip(&b.guards).enumerate() {
        for ((name, x), (_, y)) in x.parts().into_iter().zip(y.parts()) {
            if x != y {
                out.push(format!("guards[{i}].{name} by {:.5}", apart(&x, &y)));
            }
        }
    }
    out
}

/// Save, load, and then the same keys here and there: does it go on in the same way?
/// `held` are the keys that stay down, `taps` those that are pressed after so many steps.
pub(super) fn splits(g: &Game, held: &[u8], taps: &[(usize, i32)], steps: usize) -> Option<String> {
    let mut a = g.clone();
    a.sounds.clear();
    let mut b: Game = match store::decode(&store::encode(&a)) {
        Some(b) => b,
        None => return Some("the save cannot be read".into()),
    };
    for step in 0..steps {
        for g in [&mut a, &mut b] {
            for (_, code) in taps.iter().filter(|t| t.0 == step) {
                let live = !g.frozen();
                super::press(g, *code, live);
            }
            g.tick(1. / 120., held);
        }
        // Looking closely takes time.
        if step % 24 == 0 || step + 1 == steps {
            let other = differences(&a, &b);
            if !other.is_empty() {
                return Some(format!("{step} steps after loading these differ: {}", other.iter().take(12).cloned().collect::<Vec<_>>().join(", ")));
            }
            a.sounds.clear();
            b.sounds.clear();
        }
    }
    None
}

#[test]
fn whoever_plays_at_random_knows_which_key_is_the_blade() {
    assert_eq!(keys::Keys::default().meaning(BLADE), 9);
}

/// An open umbrella falls beside its owner. After loading it has to be as open as before.
#[test]
fn whoever_is_killed_right_after_loading_drops_the_umbrella_all_the_same() {
    let mut r = Rehearsal::new();
    let held = [0u8; 512];
    for _ in 0..240 {
        r.g.tick(1. / 120., &held);
    }
    let mut taken = 0;
    for i in 0..r.g.guards.len() {
        if r.g.guards[i].motion.umbrella < 0.9 {
            continue;
        }
        let mut g = r.g.clone();
        let (p, f) = (g.guards[i].b.p, g.guards[i].face.flat().unit());
        g.b = body(p - f * 1.1 + Y * 0.03);
        look_at(&mut g, p + Y * 1.3);
        // Down onto the pavement first.
        for _ in 0..12 {
            g.tick(1. / 120., &held);
        }
        if g.unsuspecting() != Some(i) {
            continue;
        }
        taken += 1;
        assert_eq!(splits(&g, &held, &[(0, 9)], 120), None, "{i}");
        if taken == 3 {
            break;
        }
    }
    assert!(taken > 0, "nobody with an umbrella could be reached");
}

struct Story(Vec<(f32, String)>);
impl Story {
    fn tell(&self) -> String {
        self.0.iter().rev().take(14).map(|(t, s)| format!("{t:.1} {s}")).collect::<Vec<_>>().join(" < ")
    }
}

fn look_at(g: &mut Game, p: V) {
    let d = (p - g.eye()).unit();
    (g.yaw, g.pitch) = (d.0.atan2(-d.2), d.1.clamp(-1., 1.).asin().clamp(-1.52, 1.52));
}
/// Things that nobody runs into by chance: the player is put next to one of them, and the
/// keys that belong to it follow.
fn prepare(g: &mut Game, what: usize, luck: &mut Luck, plan: &mut std::collections::VecDeque<(f32, Vec<i32>)>) -> String {
    let w = g.scene();
    let free = |p: V| !w.iter().any(|b| b.overlaps(bounds(p, HUMAN)));
    let here = g.b.p;
    let close = |g: &Game, f: &dyn Fn(&Guard) -> bool| -> Option<usize> {
        (0..g.guards.len()).filter(|&i| i > 0 && !g.guards[i].machine() && !g.guards[i].dormant && f(&g.guards[i])).min_by(|&a, &b| (g.guards[a].b.p - here).len().total_cmp(&(g.guards[b].b.p - here).len()))
    };
    let long = [0.1, 0.3, 0.6, 1., 1.5][luck.next(5)];
    match what {
        0..=5 => {
            // A body on the floor in front of the player: over the shoulder, and away with it.
            let Some(i) = close(g, &|b| b.up()) else { return "nobody".into() };
            let f = g.dir().flat().unit();
            let there = [f, f * -1., g.right(), g.right() * -1.].map(|d| here + d * 1.1).into_iter().find(|p| free(*p));
            let Some(there) = there.filter(|_| g.carry.is_none() && g.grab.is_none() && g.finish.is_none() && g.b.ground) else { return "no room".into() };
            g.guards[i].b.p = there;
            if luck.next(2) == 0 { g.subdue(i) } else { g.strike(i, 99, O, true) }
            look_at(g, there + Y * 0.1);
            plan.extend([(1.5, vec![]), (0.1, vec![key('F')]), (0.6, vec![]), (long, vec![LMB]), (0.4, vec![]), (long, vec![key('W'), SPACE]), (1.5, vec![]), (0.1, vec![key('F')]), (0.5, vec![])]);
            format!("body {i}")
        }
        6..=8 => {
            // Behind somebody, with a hand around the throat.
            let Some(i) = close(g, &|b| b.up() && b.b.ground) else { return "nobody".into() };
            let (p, f) = (g.guards[i].b.p, g.guards[i].face.flat().unit());
            if !free(p - f * 0.9 + Y * 0.03) || g.carry.is_some() {
                return "no room".into();
            }
            g.drop_everything();
            g.b = body(p - f * 0.9 + Y * 0.03);
            look_at(g, p + Y * 1.4);
            plan.extend([(0.05, vec![]), (0.1, vec![key('G')]), (long * 2., vec![]), (0.1, vec![[BLADE, key('F'), LMB, SPACE, key('W')][luck.next(5)]]), (1.5, vec![])]);
            format!("throat {i}")
        }
        9..=11 => {
            let i = luck.next(pipes::ROUTES.len());
            let route = &pipes::ROUTES[i];
            g.drop_everything();
            g.b = body(route.foot + route.out * 0.7 + Y * 0.03);
            look_at(g, route.foot + Y * 1.8);
            let kind = [vec![key('W')], vec![key('S')], vec![SPACE], vec![key('W'), SHIFT], vec![key('A')]][luck.next(5)].clone();
            plan.extend([(long * 3., vec![key('W')]), (long, kind), (long * 2., vec![key('W')]), (0.2, vec![[BLADE, key('G'), RMB, LMB, SPACE][luck.next(5)]])]);
            format!("pipe {i}")
        }
        12 | 13 => {
            let i = luck.next(lines::LINES.len());
            let (a, b) = lines::LINES[i];
            g.drop_everything();
            g.b = body(a + (b - a).flat().unit() * 0.9 - Y * 1.9);
            look_at(g, b);
            plan.extend([(0.3, vec![SPACE, key('W')]), (0.1, vec![key('F')]), (long * 2., vec![key('W')]), (0.2, vec![[BLADE, SPACE, RMB, LMB, key('C')][luck.next(5)]]), (1., vec![])]);
            format!("rope {i}")
        }
        14 | 15 => {
            let eye = g.eye();
            let Some(i) = (0..g.cams.len()).filter(|&i| !g.cams[i].dead && visible(&w, eye, g.cams[i].p)).min_by(|&a, &b| (g.cams[a].p - eye).len().total_cmp(&(g.cams[b].p - eye).len())) else { return "no camera".into() };
            let p = g.cams[i].p;
            look_at(g, p);
            g.energy = 100.;
            plan.extend([(0.1, vec![32]), (long * 2., vec![]), (0.1, vec![32]), (long, vec![key('W')]), (0.1, vec![[key('F'), SPACE, LMB, BLADE, 34][luck.next(5)]]), (0.5, vec![])]);
            format!("camera {i}")
        }
        16 | 17 => {
            let Some(p) = g.bits.iter().map(|b| b.p).filter(|p| (*p - here).len() < 40.).min_by(|a, b| (*a - here).len().total_cmp(&(*b - here).len())) else { return "no bottle".into() };
            let Some(to) = (0..8).map(|k| p + V((k as f32 * 0.785).sin(), 0., (k as f32 * 0.785).cos()) * 0.8).map(|q| V(q.0, q.1 - below(&w, q + Y * 0.1, 3.).min(2.) + 0.13, q.2)).find(|q| free(*q)) else { return "no room".into() };
            if g.carry.is_some() || g.grab.is_some() {
                return "hands full".into();
            }
            g.drop_everything();
            g.b = body(to);
            look_at(g, p);
            plan.extend([(0.1, vec![]), (0.1, vec![key('F')]), (long, vec![key('W')]), (0.1, vec![[BLADE, key('G'), LMB, RMB, key('F')][luck.next(5)]]), (0.8, vec![])]);
            "bottle".into()
        }
        18 | 19 => {
            // A shove: whoever it meets falls over and gets up again.
            let Some(i) = close(g, &|b| b.up() && b.b.ground) else { return "nobody".into() };
            let p = g.guards[i].b.p + Y;
            look_at(g, p);
            g.energy = 100.;
            plan.extend([(0.1, vec![33]), (long * 3., vec![]), (0.1, vec![[BLADE, key('G'), LMB, key('F'), 33][luck.next(5)]]), (1., vec![])]);
            format!("shove {i}")
        }
        20 | 21 if g.carry.is_none() && g.grab.is_none() => {
            // A few seconds at the arcade machine, and away from it in the middle of a move.
            g.drop_everything();
            g.b = body(V(16.9, 0.03, 6.2));
            look_at(g, cabinet::GLASS);
            let way = |luck: &mut Luck| vec![[key('W'), key('A'), key('S'), key('D')][luck.next(4)], [SPACE, key('W'), key('D'), LMB, CTRL][luck.next(5)]];
            let (one, two, three) = (way(luck), way(luck), way(luck));
            let away = [key('F'), key('F'), SPACE, BLADE, 33][luck.next(5)];
            plan.extend([(0.2, vec![]), (0.1, vec![key('F')]), (0.6, vec![]), (0.1, vec![SPACE]), (long, one), (long, two), (long, three), (0.1, vec![away]), (0.6, vec![SPACE]), (0.1, vec![key('F')]), (0.6, vec![])]);
            "arcade".into()
        }
        28 | 29 => {
            // A fall from high up onto somebody, bare hands or blade, and all sorts of keys
            // while the two are still on the floor.
            let Some(i) = close(g, &|b| b.up() && b.b.ground) else { return "nobody".into() };
            let p = g.guards[i].b.p + Y * 4.2;
            if !free(p) || !visible(&w, p, g.guards[i].b.p + Y) || g.carry.is_some() || g.grab.is_some() {
                return "no room".into();
            }
            g.drop_everything();
            g.b = body(p);
            look_at(g, g.guards[i].b.p);
            plan.extend([(0.05, vec![]), (0.1, vec![[key('G'), key('G'), BLADE][luck.next(3)]]), (long * 1.5, vec![key('W')]), (0.1, vec![[BLADE, key('G'), LMB, SPACE, key('F'), 33][luck.next(6)]]), (1.5, vec![])]);
            format!("fall onto {i}")
        }
        22 | 23 => {
            // In front of a pane of glass, and through it one way or another.
            let far = |i: &usize| (g.w[*i].p - here).len();
            let Some(i) = (0..g.w.len()).filter(|i| g.w[*i].kind == Kind::Glass && far(i) < 60.).min_by(|a, b| far(a).total_cmp(&far(b))) else { return "no glass".into() };
            let s = glazing::sheet(&g.w[i]);
            let side = if (here - s.p).dot(s.n) < 0. { -1. } else { 1. };
            let to = s.p + s.n * (side * (0.7 + 2. * luck.share()));
            let to = to - Y * (below(&w, to, 4.).min(4.) - 0.03);
            if !free(to) || g.carry.is_some() || g.grab.is_some() {
                return "no room".into();
            }
            g.drop_everything();
            g.b = body(to);
            look_at(g, s.p + s.u * (s.w * (luck.share() - 0.5)));
            g.energy = 100.;
            plan.extend([(0.1, vec![[BLADE, LMB, 33][luck.next(3)]]), (long, vec![]), (long * 2., vec![key('W')]), (0.1, vec![[BLADE, key('G'), LMB, SPACE, 33][luck.next(5)]]), (1., vec![])]);
            format!("glass {i}")
        }
        24..=27 => {
            // The line, at people, at things and at whatever is up there. Then anything at all.
            if g.carry.is_some() || g.grab.is_some() {
                return "hands full".into();
            }
            (g.round, g.ammo[HOOK]) = (HOOK, g.ammo[HOOK].max(3));
            let target = match luck.next(6) {
                0 => close(g, &|_| true).map(|i| g.guards[i].b.p + Y),
                1 => g.boxes.iter().map(|b| b.p + Y * 0.5).min_by(|a, b| (*a - here).len().total_cmp(&(*b - here).len())),
                _ => None,
            };
            let (turn, up) = (luck.share() * 6.28, luck.share() * 1.6 - 0.25);
            look_at(g, target.unwrap_or(g.eye() + V(turn.sin(), up, turn.cos())));
            let words = g.prospect().words();
            let next = [vec![SPACE], vec![BLADE], vec![key('G')], vec![CTRL], vec![key('W')], vec![key('S')], vec![key('A'), key('W')], vec![key('F')], vec![30], vec![LMB]];
            let (one, two) = (next[luck.next(10)].clone(), next[luck.next(10)].clone());
            plan.extend([(0.1, vec![LMB]), (long, vec![]), (long, one), (long, two), (0.8, vec![])]);
            format!("line: {words}")
        }
        32..=35 => {
            // Somebody asleep at the player's feet whose dose is nearly over (mercy.rs), or who is bound
            // already. Picked up, carried, thrown or left alone: he may wake at any moment of that.
            let Some(i) = close(g, &|b| b.up() && b.hostile() && !b.boss && b.role != Role::Hunter) else { return "nobody".into() };
            let f = g.dir().flat().unit();
            let there = [f, f * -1., g.right(), g.right() * -1.].map(|d| here + d * 1.1).into_iter().find(|p| free(*p));
            let Some(there) = there.filter(|_| g.carry.is_none() && g.grab.is_none() && g.finish.is_none() && g.b.ground) else { return "no room".into() };
            g.guards[i].b.p = there;
            g.subdue(i);
            look_at(g, there + Y * 0.1);
            let bound = what >= 34;
            if bound {
                g.mercy.dozing.retain(|d| d.who != i);
                g.mercy.bound.push(i);
            } else if let Some(d) = g.mercy.dozing.iter_mut().find(|d| d.who == i) {
                d.left = 0.2 + luck.share() * 4.;
            }
            let then = [key('F'), key('F'), LMB, BLADE, SPACE][luck.next(5)];
            plan.extend([(long * 2., vec![]), (0.1, vec![key('F')]), (long, vec![]), (long * 2., vec![key('W')]), (0.1, vec![then]), (1.5, vec![])]);
            format!("{} {i}", if bound { "bound" } else { "waking" })
        }
        30 | 31 => {
            // A few guards who know of each other and of the player (teamwork.rs), and one of them falls.
            let mut all: Vec<usize> = (1..g.guards.len()).filter(|&i| g.teams_up(i)).collect();
            all.sort_by(|&a, &b| (g.guards[a].b.p - here).len().total_cmp(&(g.guards[b].b.p - here).len()));
            let spots = level().nav.ring(here, 4., 13., 20.);
            if spots.is_empty() || all.is_empty() {
                return "nobody".into();
            }
            all.truncate(2 + luck.next(4));
            for &i in &all {
                let to = spots[luck.next(spots.len())] + Y * 0.03;
                if free(to) {
                    g.guards[i].b = body(to);
                }
                g.guards[i].known = here;
                g.guards[i].lost = 0.;
                g.think(i, [Mind::Combat, Mind::Search][luck.next(5) / 4]);
            }
            if luck.next(2) == 0 {
                g.subdue(all[0]);
            }
            plan.extend([(long, vec![key('W'), SHIFT]), (long * 2., vec![key('A'), SHIFT]), (0.1, vec![[BLADE, 34, RMB, LMB, 33][luck.next(5)]]), (long * 2., vec![key('S')])]);
            format!("team {all:?}")
        }
        _ => {
            // Down onto somebody, with the blade up or with bare hands.
            let Some(i) = close(g, &|b| b.up() && b.b.ground) else { return "nobody".into() };
            let (p, f) = (g.guards[i].b.p, g.guards[i].face.flat().unit());
            let to = p - f * (luck.share() * 2.5) + Y * (2.5 + 5. * luck.share());
            if !free(to) || g.carry.is_some() || g.grab.is_some() {
                return "no room".into();
            }
            g.drop_everything();
            g.b = body(to);
            look_at(g, p + Y);
            plan.extend([(0.1, vec![key('W')]), (0.1, vec![[BLADE, key('G')][luck.next(2)]]), (long, vec![key('W')]), (0.1, vec![[BLADE, key('G'), LMB, SPACE, RMB][luck.next(5)]]), (1.5, vec![])]);
            format!("above {i}")
        }
    }
}

/// One random game of so many seconds. Returns what went wrong.
fn play(seed: u32, seconds: f32, saves: bool, look: &mut dyn FnMut(&Game, &Story)) -> Vec<String> {
    let mut luck = Luck(seed.wrapping_mul(7919) + 17);
    let mut r = Rehearsal::new();
    let mut found: Vec<String> = Vec::new();
    let mut story = Story(Vec::new());
    r.g.all_upgrades();
    if luck.next(4) == 0 {
        r.g.all_upgrades();
    }
    r.g.refill();
    let place = luck.next(PLACES.len());
    r.g.teleport(place);
    story.0.push((0., format!("place {}", PLACES[place].0)));
    // Half of the games cannot be lost, so that they go on in the middle of a fight.
    let god = luck.next(2) == 0;
    if god {
        r.g.toggle_god();
    }
    if luck.next(3) == 0 {
        r.g.toggle_endless();
    }
    let mut t = 0f32;
    let mut held: Vec<i32> = Vec::new();
    let mut spin = (0f32, 0f32);
    let mut until = 0f32;
    let mut quiet = -1f32;
    // What the hands do next, when it takes more than one key: seconds and keys.
    let mut plan: std::collections::VecDeque<(f32, Vec<i32>)> = Default::default();
    let frame = 1. / 60.;
    while t < seconds && found.len() < 4 {
        t += frame;
        if quiet >= 0. {
            quiet += frame;
            if quiet > 12. {
                // Guards who fight or search together are not the player's hands: that goes on for as
                // long as somebody who cannot be hurt stands in front of them.
                let left: Vec<String> = busy(&r.g).into_iter().filter(|what| !what.starts_with("team")).collect();
                if !left.is_empty() && !r.g.frozen() {
                    found.push(format!("seed {seed} t {t:.1}: still {left:?} at {:?} v {:?} after 12 s without a key: {}", r.g.b.p, r.g.b.v, story.tell()));
                }
                quiet = -1.;
                until = 0.;
            }
        } else if t >= until && !plan.is_empty() && luck.next(9) != 0 {
            let (long, keys) = plan.pop_front().unwrap();
            until = t + long;
            held = keys;
            spin = (0., 0.);
            // Every now and then a second thing at the same time.
            if luck.next(6) == 0 {
                held.push([BLADE, key('G'), key('F'), LMB, RMB, SPACE, key('W'), 30 + luck.next(5) as i32][luck.next(8)]);
            }
            story.0.push((t, format!("plan {held:?}")));
        } else if t >= until {
            plan.clear();
            until = t + [0.05, 0.1, 0.2, 0.35, 0.6, 1., 1.6][luck.next(7)];
            // The legs.
            held.retain(|k| *k == LMB || *k == RMB || *k == MMB);
            match luck.next(10) {
                0..=3 => held.extend([key('W'), SHIFT]),
                4 | 5 => held.push(key('W')),
                6 => held.extend([key('W'), CTRL]),
                7 => held.push([key('A'), key('S'), key('D')][luck.next(3)]),
                _ => {}
            }
            if luck.next(3) == 0 {
                held.push(SPACE);
            }
            // The mouse is let go of after a while.
            if luck.next(3) == 0 {
                held.retain(|k| !(*k == LMB || *k == RMB || *k == MMB));
            }
            let mut said = String::new();
            match luck.next(76) {
                k @ 40.. => {
                    held.clear();
                    said = prepare(&mut r.g, k - 40, &mut luck, &mut plan);
                    until = t;
                }
                0..=2 => held.push(LMB),
                3 | 4 => held.push(RMB),
                5 => held.push(MMB),
                6..=9 => held.push(BLADE),
                10 | 11 => held.push(key('G')),
                12..=14 => held.push(key('E')),
                15 | 16 => held.push(key('F')),
                17 | 18 => held.push(key('Q')),
                19 => held.push(30 + luck.next(5) as i32),
                20 => held.push(keys::MOUSE + 4 + luck.next(2) as i32),
                21 => held.push(key('C')),
                22 => held.push(key('V')),
                23 => {
                    // In and out of the menu or the upgrades, with a few keys in between.
                    let door = [41, 43][luck.next(2)];
                    r.hands(&[door]);
                    r.frame();
                    for _ in 0..luck.next(5) {
                        r.hands(&[[40, 81, 82, 80, 79, SPACE][luck.next(6)]]);
                        r.frame();
                        r.hands(&[]);
                        r.frame();
                    }
                    (r.g.menu, r.g.shop, r.g.reading) = (false, false, None);
                    said = "menu".into();
                }
                24..=27 => {
                    // Next to somebody who is up, mostly behind them.
                    let near = r.g.b.p;
                    let mut all: Vec<usize> = (0..r.g.guards.len()).filter(|i| r.g.guards[*i].up() && !r.g.guards[*i].dormant).collect();
                    all.sort_by(|a, b| (r.g.guards[*a].b.p - near).len().total_cmp(&(r.g.guards[*b].b.p - near).len()));
                    if let Some(&i) = all.get(luck.next(6)) {
                        let b = &r.g.guards[i];
                        let (p, f) = (b.b.p, b.face.flat().unit());
                        let to = p - f * (1. + luck.share()) + Y * if luck.next(3) == 0 { 3.5 } else { 0.05 };
                        if !r.g.scene().iter().any(|b| b.overlaps(bounds(to, HUMAN))) && r.g.carry.is_none() && r.g.grab.is_none() {
                            r.g.drop_everything();
                            r.g.b = body(to);
                            r.g.yaw = f.0.atan2(-f.2);
                            r.g.pitch = if to.1 > p.1 + 1. { -1.2 } else { -0.1 };
                            said = format!("behind {i} {:?}", r.g.guards[i].role);
                        }
                    }
                }
                28 => {
                    r.g.teleport(luck.next(PLACES.len()));
                    said = r.g.msg.clone();
                }
                29 => {
                    r.g.refill();
                    said = "refill".into();
                }
                30 => {
                    r.g.round = luck.next(AMMO.len());
                    held.push(LMB);
                    said = AMMO[r.g.round].into();
                }
                31 => {
                    // Look at whoever is close, and shoot.
                    let eye = r.g.eye();
                    if let Some(b) = r.g.guards.iter().filter(|b| b.up() && !b.dormant).min_by(|a, b| (a.b.p - eye).len().total_cmp(&(b.b.p - eye).len())) {
                        let d = (b.b.p + Y * 1.2 - eye).unit();
                        (r.g.yaw, r.g.pitch) = (d.0.atan2(-d.2), d.1.clamp(-1., 1.).asin());
                        held.push(LMB);
                        said = "aim at somebody".into();
                    }
                }
                32 if saves => {
                    r.g.sounds.clear();
                    let data = store::encode(&r.g);
                    r.g = match store::decode(&data) {
                        Some(g) => g,
                        None => {
                            found.push(format!("seed {seed} t {t:.1}: a save that cannot be read: {}", story.tell()));
                            return found;
                        }
                    };
                    said = "save and load".into();
                }
                33 if luck.next(4) == 0 => {
                    r.g.cheat_key(luck.next(4) as i32);
                    said = r.g.msg.clone();
                }
                34 => {
                    // Down from somewhere, to land on whoever is there.
                    r.g.b.v = Y * 9.;
                    said = "up".into();
                }
                35 if luck.next(3) == 0 => {
                    quiet = 0.;
                    held.clear();
                    r.g.cheats.fly = false;
                    said = "all keys up".into();
                }
                36 => {
                    r.g.alarm = 20.;
                    said = "alarm".into();
                }
                _ => {}
            }
            if quiet < 0. && luck.next(6) == 0 {
                // The wheel, often with SPRINT down: a round, or the lens in the mask.
                if luck.next(4) != 0 {
                    held.push(SHIFT);
                }
                r.hands(&held);
                let up = if luck.next(4) == 0 { -1 } else { 1 };
                for _ in 0..luck.next(9) {
                    if !r.g.frozen() {
                        r.g.wheel(up);
                    }
                }
            }
            spin = ((luck.share() - 0.5) * 6., (luck.share() - 0.5) * 2.);
            if said.is_empty() {
                said = held.iter().map(|k| match *k { LMB => "LMB".into(), RMB => "RMB".into(), MMB => "MMB".into(), 4..=29 => ((b'A' + *k as u8 - 4) as char).to_string(), k => format!("{k}") }).collect::<Vec<_>>().join("+");
            }
            story.0.push((t, said));
            if story.0.len() > 400 {
                story.0.drain(..200);
            }
        }
        if quiet < 0. {
            r.g.yaw += spin.0 * frame;
            r.g.pitch = (r.g.pitch + spin.1 * frame).clamp(-1.52, 1.52);
        }
        // Dead or done: another try.
        if r.g.hp <= 0. || r.g.won {
            for _ in 0..luck.next(90) {
                r.frame();
            }
            r.hands(&[]);
            r.hands(&[key('R')]);
            r.frame();
            r.hands(&[]);
            r.g.all_upgrades();
            r.g.refill();
            r.g.teleport(luck.next(PLACES.len()));
            if god {
                r.g.cheats.god = true;
            }
            story.0.push((t, "restart".into()));
            held.clear();
        }
        if r.g.reading.is_some() {
            r.g.reading = None;
        }
        r.hands(&held);
        r.frame();
        look(&r.g, &story);
        if let Some(what) = wrong(&r.g) {
            found.push(format!("seed {seed} t {t:.1}: {what}: {}", story.tell()));
            break;
        }
    }
    found
}

/// `cargo test --release -- --ignored --nocapture hours_of_play`: many games side by side.
#[test]
#[ignore = "a search, takes a while"]
fn hours_of_play() {
    let games: u32 = std::env::var("GAMES").ok().and_then(|s| s.parse().ok()).unwrap_or(48);
    let first: u32 = std::env::var("FIRST").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    let long: f32 = std::env::var("LONG").ok().and_then(|s| s.parse().ok()).unwrap_or(300.);
    let next = std::sync::atomic::AtomicU32::new(first);
    std::thread::scope(|s| {
        for _ in 0..6 {
            s.spawn(|| loop {
                let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if seed >= first + games {
                    break;
                }
                let end = std::panic::catch_unwind(|| play(seed, long, seed % 2 == 1, &mut |_, _| {}));
                match end {
                    Ok(found) => found.iter().for_each(|f| println!("{f}")),
                    Err(_) => println!("seed {seed}: PANIC"),
                }
            });
        }
    });
}

/// `cargo test --release -- --ignored --nocapture saves_in_the_middle_of_everything`
#[test]
#[ignore = "a search, takes a while"]
fn saves_in_the_middle_of_everything() {
    let games: u32 = std::env::var("GAMES").ok().and_then(|s| s.parse().ok()).unwrap_or(24);
    let first: u32 = std::env::var("FIRST").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    let long: f32 = std::env::var("LONG").ok().and_then(|s| s.parse().ok()).unwrap_or(120.);
    let next = std::sync::atomic::AtomicU32::new(first);
    let count = std::sync::Mutex::new(std::collections::BTreeMap::<String, (usize, usize)>::new());
    std::thread::scope(|s| {
        for _ in 0..6 {
            s.spawn(|| loop {
                let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if seed >= first + games {
                    break;
                }
                let mut luck = Luck(seed + 99);
                let mut told: Vec<String> = Vec::new();
                let mut last: Vec<String> = Vec::new();
                play(seed, long, false, &mut |g, story| {
                    if g.frozen() || g.cheats.fly {
                        return;
                    }
                    let mut now = busy(g);
                    now.extend(g.limps.iter().filter(|l| !l.still || l.rise > 0.).map(|l| if l.rise > 0. { "getting up".to_string() } else { "limp".to_string() }).take(1));
                    for (on, what) in [(g.cabinet.held, "at the machine"), (g.breaks.iter().any(|b| g.clock - b.when < 3.), "falling glass"), (g.plunge.armed.is_some(), "blade raised"), (g.climber.on.is_some(), "climbing"), (g.cloak > 0., "veil"), (g.slow > 0., "overclock"), (g.carry.is_some(), "carry"), (g.held.is_some(), "bottle"), (g.remote.is_some(), "camera"), (g.arc.on > 0., "arc on"), (g.plunge.cut > 0. && g.plunge.cut < 1., "falling cut"), (g.mercy.dozing.iter().any(|d| d.left < 5.), "sleeper waking"), (!g.mercy.bound.is_empty(), "sleeper bound")] {
                        if on {
                            now.push(what.into());
                        }
                    }
                    now.retain(|s| s != "air");
                    // When something new begins, and now and then in the middle.
                    let fresh = now.iter().any(|s| !last.contains(s));
                    last = now.clone();
                    if !fresh && luck.next(if now.is_empty() { 1500 } else { 60 }) != 0 {
                        return;
                    }
                    let mut held = [0u8; 512];
                    for k in [26, 225, 44, 4, 7] {
                        held[k] = (luck.next(3) == 0) as u8;
                    }
                    let taps: Vec<(usize, i32)> = (0..3).map(|_| (luck.next(200), [9, 10, 8, keys::FIRE, 30 + luck.next(5) as i32][luck.next(5)])).collect();
                    let end = splits(g, &held, &taps, 240);
                    let mut count = count.lock().unwrap();
                    for s in &now {
                        let c = count.entry(s.clone()).or_default();
                        c.0 += 1;
                        c.1 += end.is_some() as usize;
                    }
                    if let Some(why) = end {
                        let key: String = why.split(':').next_back().unwrap_or("").chars().filter(|c| c.is_alphabetic()).collect();
                        if !told.contains(&key) && told.len() < 6 {
                            println!("seed {seed} {now:?}: {why}\n      {}", story.tell().chars().take(160).collect::<String>());
                            told.push(key);
                        }
                    }
                });
            });
        }
    });
    println!("saved in the middle of (how often, how often it went on differently):");
    for (what, (n, bad)) in count.lock().unwrap().iter() {
        println!("  {what:14} {n:5} {bad:5}");
    }
}

/// The eyes are a little behind the body on a stair, and what is aimed at depends on them.
/// So this belongs into a save like everything else.
#[test]
fn a_mission_saved_in_the_middle_of_a_flight_of_stairs_goes_on_in_exactly_the_same_way() {
    let mut r = Rehearsal::new();
    // Up the stairs of Market Row.
    r.g.b = body(V(5.6, 0.02, 17.7));
    r.g.yaw = std::f32::consts::FRAC_PI_2;
    let mut held = [0u8; 512];
    (held[26], held[225]) = (1, 1);
    let mut saved = 0;
    for step in 0..240 {
        r.g.tick(1. / 120., &held);
        if step % 5 == 0 && r.g.motion.trail < -0.04 {
            saved += 1;
            // Straight away a Glitch, which goes where the eyes look.
            let end = splits(&r.g, &held, &[(0, 30), (40, 9)], 120);
            assert_eq!(end, None, "step {step}");
        }
    }
    assert!(saved > 3, "no stairs here: {:?}", r.g.b.p);
}

/// A guard is heard when his foot lands, and glass crunches under it.
#[test]
fn a_mission_saved_while_guards_walk_goes_on_with_the_same_steps() {
    let mut r = Rehearsal::new();
    r.g.cheats.unseen = true;
    r.g.b = body(V(0., 0.32, -6.));
    let steps = |g: &Game| g.sounds.iter().filter(|c| matches!(c, Cue::GuardStep(..))).count();
    let (mut heard, mut saved) = (0, 0);
    for step in 0..1200 {
        r.g.sounds.clear();
        r.g.tick(1. / 120., &[0u8; 512]);
        // Before and after the feet have found their rhythm, and in every part of a step.
        if step % 97 != 90 {
            continue;
        }
        let mut a = r.g.clone();
        a.sounds.clear();
        let mut b: Game = store::decode(&store::encode(&a)).expect("a save that can be read");
        saved += 1;
        for k in 0..180 {
            for g in [&mut a, &mut b] {
                g.sounds.clear();
                g.tick(1. / 120., &[0u8; 512]);
            }
            assert_eq!(steps(&a), steps(&b), "{k} steps after loading, saved at {step}");
            heard += steps(&a);
        }
        assert_eq!(differences(&a, &b), Vec::<String>::new(), "saved at {step}");
    }
    assert!(saved > 8 && heard > 20, "{heard} steps heard, nobody walks here");
}

/// Drill is for the picture alone and does not go into a save. So nothing in it may matter.
#[test]
fn how_a_guard_holds_his_weapon_changes_no_rule() {
    let mut r = Rehearsal::new();
    r.g.b = body(V(0., 0.32, -6.));
    for _ in 0..240 {
        r.g.tick(1. / 120., &[0u8; 512]);
    }
    let i = (1..r.g.guards.len()).filter(|&i| r.g.guards[i].look.armed() && r.g.guards[i].up()).min_by(|&a, &b| (r.g.guards[a].b.p - r.g.b.p).len().total_cmp(&(r.g.guards[b].b.p - r.g.b.p).len())).unwrap();
    r.g.guards[i].mind = Mind::Combat;
    r.g.guards[i].known = r.g.b.p;
    let mut other = r.g.clone();
    for _ in 0..600 {
        for g in &mut other.guards {
            g.motion.drill = drill::Drill::of(7, drill::Wits { mood: drill::Mood::Fight, daze: 2., ..Default::default() });
        }
        r.g.tick(1. / 120., &[0u8; 512]);
        other.tick(1. / 120., &[0u8; 512]);
    }
    assert_eq!(differences(&r.g, &other), Vec::<String>::new());
}

/// `cargo test --release -- --ignored --nocapture longest_step`: which single steps take so
/// long that a player feels them. Every step runs several times and the shortest time
/// counts, so other programs on the computer do not matter much.
#[test]
#[ignore = "a measurement"]
fn longest_step() {
    type Scene = (&'static str, usize, i32, fn(&mut Game, usize));
    let scenes: [Scene; 10] = [
        ("standing at the start", 0, 0, |_, _| {}),
        ("alarm and a panic on the forecourt", 7, 0, |g, i| {
            if i == 10 {
                g.alarm = 25.;
                g.heat = 3;
                g.startle(g.b.p, 60.);
                g.noise.push((g.b.p, 60.));
            }
        }),
        ("everybody hunts the player in the lobby", 14, 0, |g, i| {
            g.hp = 100.;
            if i == 10 {
                g.alarm = 25.;
                g.heat = 3;
                let p = g.b.p;
                for k in 1..g.guards.len() {
                    if g.guards[k].hostile() && g.guards[k].up() && !g.guards[k].dormant {
                        g.guards[k].known = p;
                        g.think(k, Mind::Combat);
                    }
                }
            }
        }),
        ("everybody searches", 14, 0, |g, i| {
            if i == 10 {
                let p = g.b.p;
                for k in 1..g.guards.len() {
                    if g.guards[k].hostile() && g.guards[k].up() && !g.guards[k].dormant {
                        g.guards[k].known = p;
                        g.think(k, Mind::Search);
                    }
                }
            }
        }),
        ("a blast in the night market", 9, 0, |g, i| {
            if i == 10 || i == 40 {
                g.blast(g.b.p + V(2., 1., -3.), false);
            }
        }),
        ("a blast between the glass walls of the offices", 14, 0, |g, i| {
            g.hp = 100.;
            if i == 10 {
                g.b.p = V(-3.6, 10.1, -50.4);
                g.blast(V(0., 11.6, -44.4), false);
            }
            // The pieces are worked out on other threads while the cracks still run. This test is faster than
            // the clock and would have to wait for them, which nobody who plays ever does.
            if (11..240).contains(&i) {
                std::thread::sleep(std::time::Duration::from_micros(8333));
            }
        }),
        ("Impulse again and again in the lobby", 14, 0, |g, i| {
            g.hp = 100.;
            g.energy = 100.;
            if i % 60 == 10 {
                for k in 1..g.guards.len() {
                    if (g.guards[k].b.p - g.b.p).len() < 14. && g.guards[k].up() {
                        let d = V((k as f32).sin(), 0., (k as f32).cos());
                        g.guards[k].b.p = g.b.p + d * 3. + Y * 0.05;
                    }
                }
                g.power(3);
            }
        }),
        ("aiming Glitch on the roof", 22, 0, |g, i| {
            g.aim = true;
            g.yaw += 0.01;
            g.pitch = (i as f32 * 0.01).sin() * 0.5;
        }),
        ("the arc in the canteen", 2, keys::FIRE, |g, _| {
            g.round = ARC;
            g.hp = 100.;
            g.yaw += 0.01;
            g.arc.charge = 100.;
        }),
        ("fire in the kitchen", 3, 0, |g, i| {
            if i % 50 == 10 {
                let p = g.b.p + g.dir().flat() * (2. + (i / 50) as f32);
                g.blast(p + Y, false);
            }
        }),
    ];
    for (name, place, key, act) in scenes {
        let mut best = vec![f32::MAX; 720];
        for _ in 0..4 {
            let mut g = Game::new();
            g.menu = false;
            g.teleport(place);
            let mut held = [0u8; 512];
            held[key as usize] = (key != 0) as u8;
            for (i, best) in best.iter_mut().enumerate() {
                act(&mut g, i);
                let start = std::time::Instant::now();
                g.tick(1. / 120., &held);
                *best = best.min(start.elapsed().as_secs_f32() * 1000.);
                g.sounds.clear();
                g.reading = None;
            }
        }
        let mean = best.iter().sum::<f32>() / best.len() as f32;
        let mut order: Vec<usize> = (0..best.len()).collect();
        order.sort_by(|a, b| best[*b].total_cmp(&best[*a]));
        let worst: Vec<String> = order.iter().take(5).map(|i| format!("{:.2} at {i}", best[*i])).collect();
        // What a picture has to wait for: two steps at 60 pictures per second.
        println!("{name:42} mean {mean:.3} ms, worst {}", worst.join(", "));
    }
}

//! Tests for two keys that meet: one pressed within a tenth of a second of the other, in every
//! position a body can be in, with the real key table.
//!
//! A key that came first may win, and one that came second may have to wait. But the view and
//! the hands must never be thrown about by it, and when everything is over nothing may be left
//! over: no key that did nothing without a reason, no hand that is still busy.
use super::*;
use crate::render::rehearsal::Rehearsal;

const LMB: i32 = keys::MOUSE + 1;
const RMB: i32 = keys::MOUSE + 3;
const FRAMES: usize = 150;

/// Where the player is and what they are doing, as a script.
const PLACES: [(&str, &str); 24] = [
    ("alone", "at 0 0 10, look 0 0, wait .3"),
    ("behind a guard", "at 0 0 10, look 0 0, guard 1.4, wait .3"),
    ("facing a guard", "at 0 0 10, look 0 0, guard 1.8 me, wait .3"),
    ("two guards", "at 0 0 10, look 12 0, guard 1.6 me, look -14 0, guard 1.8 me, look 0 0, wait .3"),
    ("sprint", "at 0 0 14, look 0 0, guard 9, W+SHIFT .6"),
    ("slide", "at 0 0 14, look 0 0, guard 9, W+SHIFT .6, W+SHIFT+CTRL .1"),
    ("crouch", "at 0 0 10, look 0 0, guard 3, CTRL .4"),
    ("jump", "at 0 0 10, look 0 -20, guard 2.5, wait .3, SPACE .15"),
    ("high above", "at 0 0 20, look 0 0, guard 2, wait .1, at 0 5.5 19.4, look 0 -65, wait .1"),
    ("rolling", "at 0 0 20, look 0 0, guard 2, wait .1, at 0 5.5 19.4, look 0 -65, wait .1, G .05, wait .75"),
    ("getting up", "at 0 0 20, look 0 0, guard 2, wait .1, at 0 5.5 19.4, look 0 -65, wait .1, G .05, wait 1.7"),
    ("drop kill", "at 0 0 20, look 0 0, guard 2, wait .1, at 0 5.5 19.4, look 0 -65, wait .1, X .05, wait .85"),
    ("lens", "at 0 0 10, look 0 0, guard 8, wait .3, wheel 3 SHIFT, SHIFT .3"),
    ("lens folds", "at 0 0 10, look 0 0, guard 2, wait .3, wheel 3 SHIFT, SHIFT .3, wait .05"),
    ("block", "at 0 0 10, look 0 0, guard 1.8 me, wait .3, ALT .2"),
    ("aim", "at 0 0 10, look 0 0, guard 5, wait .3, RMB .2"),
    ("grip", "at 0 0 10, look 0 0, guard 1.2, wait .3, G .2"),
    ("line", "at 0 0 10, look 0 0, guard 9, round GRAPPLE, wait .3, LMB .1, wait .2"),
    ("swing", "at 0 0 -12, look 0 60, round GRAPPLE, wait .3, LMB .1, wait .4"),
    ("arc", "at 0 0 10, look 0 0, guard 5, round ARC, wait .3, LMB .3"),
    ("ladder", "at 15 0 -3.2, look 0 10, wait .2, W 1.2"),
    ("duct pipe", "at -5.8 0 2.7, look 270 10, wait .2, W 1.2"),
    ("glass", "at 0 5 -36.5, look 180 0, wait .3"),
    ("piano", "at -6.4 25 -44.25, look 270 -25, wait .3, F .1, wait 1.2"),
];
fn inputs() -> Vec<(&'static str, Vec<i32>)> {
    let c = |c: char| c as i32 - 'A' as i32 + 4;
    vec![
        ("-", vec![]), ("X", vec![c('X')]), ("FIRE", vec![LMB]), ("GLITCH", vec![RMB]), ("ALT", vec![226]), ("G", vec![c('G')]), ("F", vec![c('F')]),
        ("SPACE", vec![SPACE as i32]), ("CTRL", vec![CTRL as i32]), ("OVERCLOCK", vec![31]), ("IMPULSE", vec![33]), ("BLACKOUT", vec![34]),
        ("E", vec![c('E')]), ("WHEEL", vec![SHIFT as i32]), ("V", vec![c('V')]), ("W", vec![c('W')]),
    ]
}

/// What a hand or an eye was thrown by, the worst first.
#[derive(Default)]
struct Worst(std::collections::BTreeMap<String, (f32, String)>);
impl Worst {
    fn add(&mut self, key: String, x: f32, s: String) {
        let e = self.0.entry(key).or_insert((-1., String::new()));
        if x > e.0 {
            *e = (x, s)
        }
    }
    fn tell(&self, title: &str, count: usize) {
        // What a key does alone is not the fault of the other one.
        let alone = |place: &str, k: &str| [format!("{place}: {k} + -"), format!("{place}: - + {k}")].iter().filter_map(|n| self.0.get(n)).map(|e| e.0).fold(0f32, f32::max);
        let more = |(k, (x, _)): &(&String, &(f32, String))| {
            let (place, keys) = k.split_once(": ").unwrap();
            let (a, b) = keys.split_once(" + ").unwrap();
            *x > 1.25 * alone(place, a).max(alone(place, b)) || a == "-" && b == "-"
        };
        let mut all: Vec<_> = self.0.iter().filter(more).collect();
        all.sort_by(|a, b| b.1.0.total_cmp(&a.1.0));
        println!("== {title}");
        // A few of every place, so that one loud place does not hide the others.
        let mut told: std::collections::HashMap<&str, usize> = Default::default();
        for (k, (x, s)) in all {
            let n = told.entry(k.split(':').next().unwrap()).or_default();
            *n += 1;
            if *n <= count { println!("{x:8.2}  {k:40} {s}") }
        }
    }
}

/// `dev/test -v where_two_keys_meet`: the worst moments, in the order of how bad they are.
#[test]
#[ignore = "a search, takes a while"]
fn where_two_keys_meet() {
    let only = std::env::var("ONLY").unwrap_or_default();
    let worst = std::sync::Mutex::new([Worst::default(), Worst::default(), Worst::default(), Worst::default(), Worst::default()]);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let places: Vec<_> = PLACES.iter().filter(|p| p.0.contains(&only)).collect();
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                let (hero, _) = hero();
                let arms = hero.arms.as_ref().unwrap();
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some((place, script)) = places.get(i) else { break };
                    let mut mine = [Worst::default(), Worst::default(), Worst::default(), Worst::default(), Worst::default()];
                    for (a, first) in inputs() {
                        for (b, second) in inputs() {
                            for gap in [1, 4, 7] {
                                meet(&hero, arms, place, script, (a, &first), (b, &second), gap, &mut mine);
                            }
                        }
                    }
                    let mut all = worst.lock().unwrap();
                    for (a, b) in all.iter_mut().zip(mine) {
                        b.0.into_iter().for_each(|(k, (x, s))| a.add(k, x, s));
                    }
                }
            });
        }
    });
    let all = worst.lock().unwrap();
    for (w, t) in all.iter().zip(["the eye, m/s per picture", "the view, degrees/s per picture", "left hand, cm + degrees", "right hand, cm + degrees", "left over"]) {
        w.tell(t, 3);
    }
}

#[allow(clippy::too_many_arguments)]
fn meet(hero: &Hero, arms: &arms::Arms, place: &str, script: &str, a: (&str, &[i32]), b: (&str, &[i32]), gap: usize, out: &mut [Worst; 5]) {
    let mut r = Rehearsal::new();
    r.run(&format!("alone, unseen, rich, {script}")).unwrap();
    let mut f = Figure::default();
    let mut eyes: [Option<(V, V)>; 2] = [None; 2];
    let mut last: [Option<Seen>; 2] = [None; 2];
    let was = r.g.ammo;
    let mut held: Vec<i32>;
    let mut since = 99;
    for i in 0..FRAMES {
        held = Vec::new();
        if (2..5).contains(&i) { held.extend(a.1) }
        if (2 + gap..5 + gap).contains(&i) { held.extend(b.1) }
        r.hands(&held);
        for (n, at) in [(a.0, 3), (b.0, 3 + gap)] {
            if n == "WHEEL" && i == at && !r.g.frozen() { r.g.wheel(1) }
        }
        r.frame();
        let g = &r.g;
        if g.third { continue }
        if g.poise.power == 0 && g.poise.cast < 0.05 { since = 0 }
        since += 1;
        let warped = since < 24;
        let (p, yaw, pitch, roll) = g.sight();
        let now = (p, V(yaw.to_degrees(), pitch.to_degrees(), roll.to_degrees()));
        let name = format!("{place}: {} + {}", a.0, b.0);
        let story = format!("gap {gap}, picture {i}");
        if let ([Some(y), Some(x)], false) = (eyes, warped) {
            out[0].add(name.clone(), ((now.0 - y.0) - (y.0 - x.0)).len() * 60., story.clone());
            out[1].add(name.clone(), ((now.1 - y.1) - (y.1 - x.1)).len() * 60., story.clone());
        }
        eyes = [Some(now), eyes[0]];
        hero.raise(arms, g, g.eye(), &mut f);
        let s = seen(g, &f, arms);
        if let ([Some(y), Some(x)], false) = (last, warped) {
            for n in 0..2 {
                if let Some((way, turn)) = jolt(g, &[s, y, x], n) {
                    out[2 + n].add(name.clone(), way * 100. + turn * 0.12, format!("{way:.3} m {turn:.0} deg at {:.2?}, {story}", s.hand[n].at));
                }
            }
        }
        last = [Some(s), last[0]];
    }
    let g = &r.g;
    let name = format!("{place}: {} + {}", a.0, b.0);
    let mut left: Vec<&str> = Vec::new();
    for (on, what) in [(g.trigger.pulled(), "trigger"), (g.optic > 0., "lens"), (g.aim, "aim"), (g.block, "block"), (g.finish.is_some(), "finish"), (g.poise.cuts.asked, "asked"), (g.slide > 0., "slide"), (g.arc.lit, "arc")] {
        if on { left.push(what) }
    }
    if !left.is_empty() {
        out[4].add(name, 1., format!("gap {gap}: {left:?} {:?}", was == g.ammo));
    }
}

/// `dev/test -v what_everybody_makes_of_it`: blade, spike and SUBDUE from the front and from behind
/// at everybody in the mission, at their posts, and where they are afterwards.
#[test]
#[ignore = "a search, takes a while"]
fn what_everybody_makes_of_it() {
    let start = Rehearsal::new();
    let mut told: std::collections::BTreeMap<String, usize> = Default::default();
    for (what, key) in [("X", 27), ("FIRE", LMB), ("G", 10), ("IMPULSE", 33)] {
        for i in 0..start.g.guards.len() {
            for side in [1f32, -1.] {
                let mut r = Rehearsal::new();
                r.run("unseen, rich, god").unwrap();
                let b = &r.g.guards[i];
                if !b.up() || b.dormant { continue }
                let (p, f, role, size) = (b.b.p, b.face.flat().unit(), b.role, b.size());
                let to = p + f * (side * 1.15) + Y * 0.02;
                if r.g.scene().iter().any(|w| w.overlaps(bounds(to, HUMAN))) { continue }
                r.g.b = body(to);
                let d = (p + Y * (size.1 * 1.4) - r.g.eye()).unit();
                (r.g.yaw, r.g.pitch) = (d.0.atan2(-d.2), d.1.clamp(-1., 1.).asin());
                let hp = r.g.guards[i].hp;
                let k = if key == 27 { 4 + (b'X' - b'A') as i32 } else { key };
                r.hands(&[k]);
                (0..3).for_each(|_| r.frame());
                r.hands(&[]);
                (0..210).for_each(|_| r.frame());
                let b = &r.g.guards[i];
                let way = b.b.p - p;
                let w = r.g.scene();
                let mut odd = Vec::new();
                if way.flat().len() > 3.5 { odd.push("far away") }
                if way.1 < -0.6 { odd.push("fell") }
                if way.1 > 0.5 { odd.push("rose") }
                if !b.up() && b.motion.speed > 0.3 { odd.push("slides on") }
                if (b.hp == hp && !b.sleep) && what != "IMPULSE" { odd.push("unhurt") }
                let floor = below(&w, b.b.p + Y * 0.3, 9.) - 0.3;
                if !b.up() && floor > 0.35 { odd.push("hangs in the air") }
                if odd.is_empty() { continue }
                println!("{what} {} {i} {role:?} {:?}: {odd:?} {:.1?} from {p:.1?}, \"{}\" floor {floor:.2}", if side > 0. { "front" } else { "back" }, b.motion.act, way, r.g.msg);
                *told.entry(format!("{what} {role:?} {odd:?}")).or_default() += 1;
            }
        }
    }
    told.iter().for_each(|t| println!("{t:?}"));
}

#[test]
fn a_turret_stays_where_it_is_bolted_down_and_nobody_calls_it_a_kill() {
    for key in ["X", "4", "round BLAST, LMB"] {
        let mut r = Rehearsal::new();
        let i = r.g.guards.iter().position(|b| b.role == crate::Role::Turret).unwrap();
        let p = r.g.guards[i].b.p;
        r.run(&format!("unseen, rich, at {} {} {}, look 0 -10, wait .5, {key} .05, wait 1.5", p.0, p.1, p.2 + 1.4)).unwrap();
        let b = &r.g.guards[i];
        // Impulse only dents it.
        assert!(b.hp <= (key == "4") as i32 && r.g.msg != "SILENT KILL", "{key}: {} left, \"{}\"", b.hp, r.g.msg);
        assert!((b.b.p - p).flat().len() < 0.05, "{key}: moved from {p:?} to {:?}", b.b.p);
    }
}

/// Voss is what the mission is about, and he lands under the player like anybody else.
#[test]
fn voss_can_be_rolled_over_or_killed_out_of_a_fall_and_the_mission_knows() {
    for (key, told) in [("G", false), ("G", true), ("X", false)] {
        let mut r = Rehearsal::new();
        r.run("unseen, rich, at 0 5.5 19.4, look 0 -65").unwrap();
        let i = r.g.guards.iter().position(|b| b.boss).unwrap();
        r.g.exposed = told;
        r.g.guards.iter_mut().enumerate().filter(|(j, _)| *j != i).for_each(|(_, b)| b.dormant = true);
        r.g.guards[i].b.p = V(0., 0., 18.);
        r.run(&format!("wait .1, {key} .05, wait 2.6")).unwrap();
        let b = &r.g.guards[i];
        assert!(b.sleep || b.hp <= 0, "{key} {told}: \"{}\"", r.g.msg);
        assert_eq!(b.hp <= 0, r.g.fate != crate::Fate::Active);
    }
}

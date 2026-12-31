//! The player against one, two, three or five guards, hundreds of times: a measurement.
//!
//! Whoever changes how guards fight wants to know whether it became harder, and nobody can play
//! four hundred fights in an evening. So three simple players do. One runs away from
//! everybody, one goes for the closest guard with the blade, and one slips round a corner and
//! waits there for whoever comes. None of them is clever. They are only the same
//! before and after.
use super::*;

const DT: f32 = 1. / 120.;
const W: usize = 26;
const SHIFT: usize = 225;
/// A fight is over after this time in any case, in seconds.
const LONG: f32 = 45.;
/// And the player has got away when nobody has seen them for so long.
const GONE: f32 = 8.;

/// Where it happens: rooms, corridors, stairs, streets.
const GROUNDS: [(&str, V); 8] = [
    ("lobby", V(0., 0.3, -42.)),
    ("offices", V(-3., 5., -42.)),
    ("labs", V(-2., 10., -40.)),
    ("archive", V(0., 15., -40.)),
    ("gardens", V(-3., 20., -40.)),
    ("market", V(26., 0., 2.)),
    ("street", V(0., 0., 8.)),
    ("station", V(-30., -6., -6.)),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Style {
    Runs,
    Fights,
    Waits,
}

/// What became of it.
#[derive(Clone, Copy, Debug, Default)]
pub struct End {
    pub died: bool,
    pub away: bool,
    pub down: usize,
    pub time: f32,
    pub lost: f32,
}

/// `n` guards who have just seen the player, on one of the [`GROUNDS`]. Everybody else is gone.
pub fn meeting(place: usize, n: usize, seed: u32) -> Game {
    let nav = &level().nav;
    let luck = |k: u32| chance(seed.wrapping_mul(7919).wrapping_add(k.wrapping_mul(104_729)));
    let mut g = Game::new();
    g.menu = false;
    // Everybody for himself, as it was before there were teams.
    g.team.off = std::env::var("ALONE").is_ok();
    g.cams.clear();
    let start = nav.nodes[nav.nearest(GROUNDS[place].1).expect("nobody can stand there")];
    let around = nav.ring(start, 0., 5., 7.);
    let start = around[(luck(1) * around.len() as f32) as usize % around.len()];
    g.b = body(start + Y * 0.02);
    for b in &mut g.guards {
        (b.b.p, b.sleep, b.found, b.missed) = (V(0., -60., 0.), true, true, true);
    }
    let post = level().cast.iter().position(|s| s.role == Role::Guard && s.route.len() == 1).unwrap();
    let roles = [Role::Guard, Role::Guard, Role::Enforcer, Role::Guard, Role::Warden];
    let spots = nav.ring(start, 6., 15., 24.);
    let mut taken: Vec<V> = Vec::new();
    for (k, role) in roles.into_iter().take(n).enumerate() {
        let i = (1..g.guards.len()).find(|&i| g.guards[i].role == role && g.guards[i].sleep).unwrap();
        let free = |p: &V| taken.iter().all(|t| (*t - *p).len() > 2.);
        // They come from the same side, more or less, as a patrol does.
        let pick = |j: u32| spots[(luck(10 + 40 * k as u32 + j) * spots.len() as f32) as usize % spots.len()];
        let near = |p: &V| taken.first().is_none_or(|t| (*t - *p).len() < 9.);
        let at = (0..39).map(pick).find(|p| free(p) && near(p)).unwrap_or(pick(39));
        taken.push(at);
        let b = &mut g.guards[i];
        (b.b, b.sleep, b.found, b.missed, b.home, b.wait, b.spawn) = (body(at + Y * 0.02), false, false, false, at, 99., post);
        b.face = (start - at).flat().unit();
    }
    g
}

/// The guards who take part.
fn team(g: &Game) -> Vec<usize> {
    (1..g.guards.len()).filter(|&i| g.guards[i].b.p.1 > -20.).collect()
}

pub fn fight(place: usize, n: usize, seed: u32, style: Style) -> End {
    let nav = &level().nav;
    let mut g = meeting(place, n, seed);
    let who = team(&g);
    let first = who[0];
    let at = g.b.p;
    (g.guards[first].alert, g.guards[first].known) = (1., at);
    let (mut way, mut due, mut still) = (Vec::<V>::new(), 0f32, 0f32);
    let mut out = End::default();
    let mut lost = 0f32;
    let mut trips = 0u32;
    while out.time < LONG {
        out.time += DT;
        let here = g.b.p;
        due -= DT;
        let up: Vec<usize> = who.iter().copied().filter(|&i| g.guards[i].up()).collect();
        if up.is_empty() {
            break;
        }
        let nearest = up.iter().copied().min_by(|&a, &b| (g.guards[a].b.p - here).len().total_cmp(&(g.guards[b].b.p - here).len())).unwrap();
        let close = (g.guards[nearest].b.p - here).len();
        let seen = up.iter().any(|&i| g.guards[i].sees);
        let hides = style != Style::Fights;
        if due <= 0. || still > 0.6 || hides && way.is_empty() && seen {
            // Nobody thinks 120 times a second.
            due = if hides { 1.6 } else { 0.4 };
            still = 0.;
            trips += 1;
            let choose = |p: &V| {
                let hidden = up.iter().filter(|&&i| !visible(&g.w, g.guards[i].head(), *p + Y * 1.4)).count() as f32;
                let far = up.iter().map(|&i| (g.guards[i].b.p - *p).len()).fold(99., f32::min);
                let luck = chance((p.0 * 31. + p.2 * 17.) as i32 as u32 ^ seed.wrapping_mul(97).wrapping_add(trips));
                if style == Style::Runs { hidden * 4. + far + luck * 4. } else { hidden * 9. - (*p - here).len() + luck * 2. }
            };
            let (near, wide) = if style == Style::Runs { (7., 20.) } else { (1.5, 10.) };
            let stays = style == Style::Waits && !seen;
            if !stays {
                let goal = if hides {
                    // A few dozen of the places are enough.
                    let all = nav.ring(here, near, wide, wide * 1.7);
                    let step = (all.len() / 40).max(1);
                    all.into_iter().step_by(step).max_by(|a, b| choose(a).total_cmp(&choose(b))).unwrap_or(here)
                } else {
                    g.guards[nearest].b.p
                };
                way = nav.path(here, goal).unwrap_or_default();
                way.reverse();
            }
        }
        while way.last().is_some_and(|p| (*p - here).flat().len() < 0.35) {
            way.pop();
        }
        let mut held = [0u8; 512];
        let mut look = way.last().map(|p| V(p.0, g.eye().1, p.2));
        // The blade, as soon as somebody is within its reach. Whoever runs only runs.
        let reach = style != Style::Runs && close < 2.4 && visible(&g.w, g.eye(), g.guards[nearest].b.p + Y * 1.2);
        if reach {
            look = Some(g.guards[nearest].b.p + Y * 1.2);
        }
        if let Some(p) = look {
            let d = (p - g.eye()).unit();
            (g.yaw, g.pitch) = (d.0.atan2(-d.2), d.1.clamp(-1., 1.).asin());
            held[W] = (close > 1.1 || !reach) as u8;
            held[SHIFT] = 1;
        } else if hides {
            // Around the corner, the eyes on whoever comes.
            let d = (g.guards[nearest].head() - g.eye()).unit();
            (g.yaw, g.pitch) = (d.0.atan2(-d.2), d.1.clamp(-1., 1.).asin());
        }
        if reach && g.cool <= 0. {
            g.attack(true);
        }
        let before = g.hp;
        g.tick(DT, &held);
        out.lost += (before - g.hp).max(0.);
        g.sounds.clear();
        g.reading = None;
        if g.hp <= 0. {
            out.died = true;
            break;
        }
        still = if !way.is_empty() && (g.b.p - here).flat().len() < 0.003 { still + DT } else { 0. };
        lost = if up.iter().any(|&i| g.guards[i].sees) { 0. } else { lost + DT };
        if lost > GONE {
            out.away = true;
            break;
        }
    }
    out.down = who.iter().filter(|&&i| !g.guards[i].up()).count();
    out
}

/// `GAMES=8 dev/test -v duel_against`: so many fights on each ground, for every style and number.
/// With `ALONE=1` in front nobody works together, for the comparison.
#[test]
#[ignore = "a measurement"]
fn duel_against_one_two_three_and_five_guards() {
    let games: usize = std::env::var("GAMES").ok().and_then(|s| s.parse().ok()).unwrap_or(8);
    let all: Vec<(Style, usize, usize, u32)> = [Style::Runs, Style::Fights, Style::Waits].into_iter()
        .flat_map(|s| [1, 2, 3, 5].into_iter().flat_map(move |n| (0..GROUNDS.len()).flat_map(move |p| (0..games).map(move |k| (s, n, p, k as u32))))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..12 {
            s.spawn(|| loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(&(style, n, place, seed)) = all.get(k) else { break };
                let end = fight(place, n, seed * 31 + place as u32, style);
                done.lock().unwrap().push((k, end));
            });
        }
    });
    let mut ends = done.into_inner().unwrap();
    ends.sort_by_key(|e| e.0);
    for style in [Style::Runs, Style::Fights, Style::Waits] {
        for n in [1, 2, 3, 5] {
            let some: Vec<End> = ends.iter().filter(|(k, _)| (all[*k].0, all[*k].1) == (style, n)).map(|e| e.1).collect();
            let mean = |f: &dyn Fn(&End) -> f32| some.iter().map(f).sum::<f32>() / some.len() as f32;
            println!("{:7} against {n}: died {:3.0} %, got away {:3.0} %, {:.2} guards down, lost {:3.0} hp, {:4.1} s", format!("{style:?}"),
                mean(&|e| e.died as u8 as f32) * 100., mean(&|e| e.away as u8 as f32) * 100., mean(&|e| e.down as f32), mean(&|e| e.lost), mean(&|e| e.time));
        }
    }
}

/// `PLACE=1 N=3 SEED=5 dev/test -v one_fight_told`: who calls what, and who does what, second by second.
/// The player disappears after two seconds and is not there any more.
#[test]
#[ignore = "tells a story"]
fn one_fight_told() {
    let number = |name: &str, usual: usize| std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(usual);
    let mut g = meeting(number("PLACE", 0), number("N", 3), number("SEED", 1) as u32);
    let who = team(&g);
    let at = g.b.p;
    g.cheats.god = true;
    (g.guards[who[0]].alert, g.guards[who[0]].known) = (1., at);
    println!("the player is at {at:.1?}");
    let mut last = vec![String::new(); g.guards.len()];
    for step in 0..(number("LONG", 40) * 120) {
        if step == number("HIDE", 240) {
            g.cloak = 999.;
        }
        g.tick(DT, &[0; 512]);
        let t = step as f32 * DT;
        for c in std::mem::take(&mut g.sounds) {
            if let Cue::Bark(p, b) = c {
                let i = who.iter().min_by(|a, b| (g.guards[**a].head() - p).len().total_cmp(&(g.guards[**b].head() - p).len())).unwrap();
                println!("{t:5.1}       {i}: {b:?}!");
            }
        }
        for &i in &who {
            let b = &g.guards[i];
            let now = format!("{:?} {:?} {:?} {}", b.mind, b.duty.part, b.duty.stage, if b.sees { "sees" } else { "" });
            if now != last[i] {
                println!("{t:5.1} {i} {:?} at {:.1} {:.1} {:.1}: {now} post {:.1?}", b.role, b.b.p.0, b.b.p.1, b.b.p.2, b.duty.post);
                last[i] = now;
            }
        }
    }
}

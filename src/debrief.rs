//! The page after the mission: how it was played, what was found, and the best of all times.
//!
//! A number says little by itself. So every one stands next to the best there ever was, and
//! beside them are two short lists: how somebody can be good at this, and what there is to find.
//! A mark that was earned stays earned in every later game, dimmed until it is earned again. What was
//! never found has no name yet, only a place in the list.
//!
//! The best results are in the file `records`, next to the options. A mission in which a test
//! function was used counts for nothing. The rules only keep the numbers (`Tally`), and nothing
//! here changes them.
use super::*;
use std::time::Instant;

/// Quick enough to be proud of, in seconds.
const SWIFT: f32 = 15. * 60.;
/// One line after the other appears, so many seconds apart.
const PACE: f32 = 0.09;
/// From one line of numbers to the next. Ten of them have to fit above the keys.
const STEP: f32 = 24.;

/// Something one can be good at, or something there is to find.
struct Mark {
    /// Its name in the file, and on the page.
    key: &'static str,
    name: &'static str,
    /// What it means, for whoever has it.
    why: &'static str,
    got: fn(&Game) -> bool,
}
const fn mark(key: &'static str, name: &'static str, why: &'static str, got: fn(&Game) -> bool) -> Mark {
    Mark { key, name, why, got }
}
const CRAFT: [Mark; 6] = [
    mark("unseen", "UNSEEN", "NOBODY RECOGNISED YOU", |g| g.tally.spotted == 0),
    mark("silence", "SILENCE", "THE ALARM NEVER RANG", |g| g.tally.alarms == 0),
    mark("mercy", "MERCY", "NOBODY HAD TO DIE", |g| g.tally.kills + g.tally.civilians == 0 && g.fate != Fate::Killed),
    mark("tidy", "NOT A TRACE", "NO BODY WAS EVER FOUND", |g| g.tally.found == 0),
    mark("unplugged", "UNPLUGGED", "NOT ONE POWER USED", |g| g.tally.casts.iter().all(|n| *n == 0)),
    mark("swift", "SWIFT", "OUT WITHIN FIFTEEN MINUTES", |g| g.tally.time < SWIFT),
];
const FINDS: [Mark; 6] = [
    mark("song", "THE SONG", "YOUR HANDS REMEMBERED IT", |g| g.piano.known.is_some()),
    mark("truth", "THE WHOLE TRUTH", "THE DISTRICT KNOWS", |g| g.exposed),
    mark("cells", "NOBODY LEFT BEHIND", "EVERY CELL IS EMPTY", |g| g.guards.iter().filter(|b| b.role == Role::Subject).count() == g.tally.rescued.max(0) as usize),
    mark("room", "THE ROOM", "IT IS NOT ON THE PLANS", |g| g.notes.contains(&mission::NOTE_NULL)),
    mark("home", "YOUR OLD FRONT DOOR", "SOMEBODY KEPT THE LETTER", |g| g.notes.contains(&mission::NOTE_HOME)),
    mark("debts", "PAID IN FULL", "LETHE HOUSE OWES NOTHING", |g| g.forgiven),
];

/// What is compared: its name in the file and on the page, and how to read it. Less is better.
/// Only whoever is put to sleep instead of killed is no matter of more or less.
const COUNTS: [(&str, &str, fn(&Game) -> i32); 6] = [
    ("time", "TIME", |g| g.tally.time as i32),
    ("spotted", "TIMES SPOTTED", |g| g.tally.spotted),
    ("alarms", "ALARMS", |g| g.tally.alarms),
    ("kills", "KILLS", |g| g.tally.kills + g.tally.civilians),
    ("found", "BODIES FOUND", |g| g.tally.found),
    (ASLEEP, "SUBDUED", |g| g.tally.subdued),
];
const ASLEEP: &str = "subdued";

/// The best of all missions that were finished.
#[derive(Default)]
pub(in super::super) struct Records {
    missions: i32,
    best: [Option<i32>; COUNTS.len()],
    earned: Vec<String>,
    /// Which of the numbers and marks this mission was the first to reach.
    fresh: Vec<&'static str>,
    /// Since when the page has been there. None as long as the mission goes on.
    since: Option<Instant>,
}

impl Records {
    /// Whatever is wrong in the file is left out.
    fn read(text: &str) -> Self {
        let mut r = Self::default();
        for line in text.lines() {
            let (name, value) = line.split_once(' ').unwrap_or((line, ""));
            let number = value.trim().parse::<i32>().ok().filter(|n| *n >= 0);
            if name == "missions" {
                r.missions = number.unwrap_or(0);
            } else if name == "mark" {
                r.earned.extend(marks().filter(|m| m.key == value.trim()).map(|m| m.key.to_string()));
            } else if let Some(i) = COUNTS.iter().position(|c| c.0 == name) {
                r.best[i] = number;
            }
        }
        r
    }
    fn write(&self) -> String {
        let numbers = COUNTS.iter().zip(self.best).filter_map(|(c, b)| Some(format!("{} {}\n", c.0, b?)));
        let marks = self.earned.iter().map(|k| format!("mark {k}\n"));
        [format!("missions {}\n", self.missions)].into_iter().chain(numbers).chain(marks).collect()
    }
    /// Compare a finished mission with all before it, and remember what was better.
    fn judge(&mut self, g: &Game) {
        self.fresh.clear();
        if g.tally.tested {
            return;
        }
        for (i, (key, _, count)) in COUNTS.iter().enumerate().filter(|(_, c)| c.0 != ASLEEP) {
            let now = count(g);
            if self.best[i].is_none_or(|b| now < b) {
                // The first mission is not a record, it is the first mission.
                if self.missions > 0 {
                    self.fresh.push(key);
                }
                self.best[i] = Some(now);
            }
        }
        for m in marks().filter(|m| (m.got)(g)) {
            if !self.earned.iter().any(|k| k == m.key) {
                self.earned.push(m.key.into());
                self.fresh.push(m.key);
            }
        }
        self.missions += 1;
    }
    /// Once per picture. The moment the mission is won its results are compared and stored.
    pub fn follow(&mut self, g: &Game) {
        if !g.away() {
            self.since = None;
        } else if self.since.is_none() {
            *self = settings::kept("records").map_or_else(Self::default, |t| Self::read(&t));
            self.judge(g);
            self.since = Some(Instant::now());
            if !g.tally.tested {
                settings::keep("records", self.write().as_bytes());
            }
        }
    }
    /// For photographs: as if this and three other missions had been played.
    pub fn sample(&mut self, g: &Game) {
        *self = Self::read("missions 3\ntime 1312\nspotted 4\nalarms 1\nkills 6\nfound 2\nmark song\nmark tidy\nmark truth\n");
        self.judge(g);
    }
}
fn marks() -> impl Iterator<Item = &'static Mark> {
    CRAFT.iter().chain(&FINDS)
}

/// The room of the tower that was entered first, the power that was used most, and what became
/// of the man on top.
fn ways(g: &Game) -> [(&'static str, String); 4] {
    let first = g.tally.entry.and_then(|i| level().zones.get(i)).map_or("NOT AT ALL", |z| z.name);
    let names = ["GLITCH", "OVERCLOCK", "GHOSTWIRE", "IMPULSE", "BLACKOUT", "GRAPPLE"];
    let most = names.iter().zip(g.tally.casts).filter(|(_, n)| *n > 0).max_by_key(|(_, n)| *n);
    let voss = match g.fate {
        Fate::Active => "AT LARGE",
        Fate::Killed => "KILLED",
        Fate::Severed => "SEVERED",
    };
    [
        ("WAY INTO THE TOWER", first.into()),
        ("MOST USED", most.map_or("YOUR OWN HANDS".into(), |(name, n)| format!("{name}   {n} X"))),
        ("MERCY PAID", paid(g.mercy_pay())),
        ("DIRECTOR VOSS", voss.into()),
    ]
}

/// What sparing people has earned, in words.
fn paid((credits, shards): (i32, i32)) -> String {
    match (credits, shards) {
        (0, 0) => "NOTHING".into(),
        (c, 0) => format!("{c} CREDITS"),
        (c, n) => format!("{c} CREDITS   +{n} SHARD"),
    }
}

/// Beside the number of people put to sleep: what became of them. Nothing when nothing did.
fn sleepers(g: &Game) -> String {
    let (tied, woke) = (g.mercy.tied, g.mercy.woke);
    match (tied > 0, woke > 0) {
        (true, true) => format!("{tied} BOUND   {woke} WOKE"),
        (true, false) => format!("{tied} BOUND"),
        (false, true) => format!("{woke} WOKE"),
        (false, false) => String::new(),
    }
}

/// What the verdict means, below it.
fn meaning(verdict: &str) -> &'static str {
    match verdict {
        "NULL REFERENCE" => "NOBODY SAW YOU. NOBODY DIED. HE WILL NOT REMEMBER WHY.",
        "GHOST" => "ONE MAN IS DEAD, AND THERE IS NOBODY TO ASK.",
        "CLEAN HANDS" => "THEY SAW YOU, AND ALL OF THEM WILL WAKE UP.",
        "UNSEEN BLADE" => "THEY KNOW WHAT YOU DID. NOBODY KNOWS WHO DID IT.",
        "MONSTER" => "SOME OF THEM ONLY WORKED HERE.",
        "MASSACRE" => "THERE IS NOBODY LEFT TO FORGET YOU.",
        "PREDATOR" => "THEY WILL TELL EACH OTHER ABOUT TONIGHT.",
        _ => "IN AND OUT. THE REST IS PAPERWORK.",
    }
}

fn clock(seconds: i32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

pub(super) unsafe fn draw(g: &Game, records: &Records, width: f32) {
    title(width, "MISSION 01   /   A DEBT OF MEMORY");
    text(56., 264., if g.won { "EXTRACTED" } else { "SIGNAL LOST" }, 6., if g.won { ICE } else { RED });
    let age = records.since.map_or(99., |s| s.elapsed().as_secs_f32());
    // Lines fade in from the top to the bottom.
    let shown = |n: usize| ((age - 0.35 - n as f32 * PACE) / 0.25).clamp(0., 1.);
    let mut top = 340.;
    if g.won {
        text(56., 322., g.verdict(), 3., GOLD);
        text(57., 352., meaning(g.verdict()), 1.5, DIM);
        top = 394.;
    }
    // How it went, and the best so far.
    if g.won && records.missions > 1 {
        right(560., top - 18., "BEST", 1.3, DIM, 1.);
    }
    for (i, (key, name, count)) in COUNTS.iter().enumerate() {
        let (y, a) = (top + i as f32 * STEP, shown(i));
        let read = |n: i32| if *key == "time" { clock(n) } else { n.to_string() };
        faint(57., y, name, 1.9, WHITE, a);
        let fresh = records.fresh.contains(key);
        faint(330., y, &read(count(g)), 1.9, if fresh { ICE } else { GOLD }, a);
        if *key == ASLEEP {
            // This line has no best. Its room tells what became of the sleepers.
            right(560., y + 2., &sleepers(g), 1.5, if g.mercy.woke > 0 { RED } else { ICE }, a);
        }
        if !g.won || records.missions < 2 || *key == ASLEEP {
            continue;
        }
        if fresh {
            right(560., y, "NEW BEST", 1.6, ICE, a);
        } else if let Some(b) = records.best[i] {
            right(560., y, &read(b), 1.9, DIM, a);
        }
    }
    let below = top + COUNTS.len() as f32 * STEP + 8.;
    for (i, (name, value)) in ways(g).iter().enumerate() {
        let (y, a) = (below + i as f32 * STEP, shown(COUNTS.len() + i));
        faint(57., y, name, 1.9, WHITE, a);
        faint(330., y, value, 1.9, GOLD, a);
    }
    if g.tally.tested {
        text(57., below + 4. * STEP + 2., "A TEST FUNCTION WAS ON. THIS ONE DOES NOT COUNT.", 1.5, RED);
    }
    text(56., 672., "R   /   REPLAY        F8   /   LOAD QUICKSAVE", 2., GOLD);
    if !g.won {
        return;
    }
    // Beside it, on the dimmed picture: what it was worth.
    // A narrow window has less room for it.
    let wide = (width - 640. - 48.).clamp(250., 400.);
    let x = 640. + ((width - 640. - wide) * 0.5).max(24.);
    shade(640., 0., width - 640., 720., 0.55, 0.35);
    for (k, (heading, list)) in [("HOW YOU DID IT", &CRAFT), ("WHAT YOU FOUND", &FINDS)].into_iter().enumerate() {
        let y = 84. + k as f32 * 300.;
        let count = list.iter().filter(|m| (m.got)(g)).count();
        text(x, y, heading, 2.2, ICE);
        right(x + wide, y, &format!("{count} / {}", list.len()), 2.2, ICE, 1.);
        rect(x, y + 24., wide, 2., ICE, 0.35);
        for (i, m) in list.iter().enumerate() {
            let (y, a) = (y + 44. + i as f32 * 40., shown(COUNTS.len() + 3 + k * list.len() + i));
            let (now, before) = ((m.got)(g), records.earned.iter().any(|e| e == m.key));
            let fresh = records.fresh.contains(&m.key);
            // A bright one has just been earned, a hollow one belongs to an earlier night.
            diamond(x + 9., y + 7., 8., if now { ICE } else { DIM }, a * if now || before { 1. } else { 0.35 });
            if !now {
                diamond(x + 9., y + 7., 5., INK, a * if before { 1. } else { 0.6 });
            }
            // What nobody has found yet keeps its secret.
            let secret = k == 1 && !now && !before;
            faint(x + 32., y - 2., if secret { "?" } else { m.name }, 1.9, if now { WHITE } else { DIM }, a);
            // How to earn a mark is no secret. What there is to find is one.
            if now || k == 0 {
                faint(x + 32., y + 17., m.why, 1.25, DIM, a * if now { 1. } else { 0.6 });
            }
            if fresh && now {
                right(x + wide, y, "FIRST TIME", 1.4, GOLD, a);
            } else if before && !now {
                right(x + wide, y, "EARNED BEFORE", 1.4, DIM, a * 0.8);
            }
        }
    }
}

/// Text that is still on its way in: it comes from a little further left.
unsafe fn faint(x: f32, y: f32, s: &str, z: f32, c: u32, a: f32) {
    if a > 0.02 {
        // The letters have no strength of their own, so they come out of the dark.
        let part = |shift: u32| ((c >> shift & 255) as f32 * a + (INK >> shift & 255) as f32 * (1. - a)) as u32;
        text(x - 10. * (1. - a) * (1. - a), y, s, z, part(16) << 16 | part(8) << 8 | part(0));
    }
}
unsafe fn right(x: f32, y: f32, s: &str, z: f32, c: u32, a: f32) {
    faint(x - measure(s, z), y, s, z, c, a);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn won() -> Game {
        let mut g = Game::new();
        g.won = true;
        g.tally.time = 1000.;
        g
    }

    #[test]
    fn only_a_better_mission_changes_the_best() {
        let mut r = Records::default();
        let mut g = won();
        g.tally.spotted = 3;
        r.judge(&g);
        assert!(r.best[..2] == [Some(1000), Some(3)] && !r.fresh.contains(&"time"), "the first one is no record");
        (g.tally.time, g.tally.spotted) = (1200., 1);
        r.judge(&g);
        assert_eq!(r.best[..2], [Some(1000), Some(1)]);
        assert!(r.fresh.contains(&"spotted") && !r.fresh.contains(&"time"));
        assert_eq!(r.missions, 2);
    }
    #[test]
    fn a_mark_is_kept_and_a_test_function_earns_none() {
        let mut r = Records::default();
        let mut g = won();
        g.forgiven = true;
        r.judge(&g);
        assert!(r.fresh.contains(&"debts") && r.fresh.contains(&"unseen"));
        g.forgiven = false;
        r.judge(&g);
        assert!(!r.fresh.contains(&"debts") && r.earned.iter().any(|k| k == "debts"));
        let before = r.write();
        g.tally.tested = true;
        g.tally.time = 1.;
        r.judge(&g);
        assert_eq!(r.write(), before);
    }
    #[test]
    fn the_file_survives_a_round_trip_and_bad_input() {
        let mut r = Records::default();
        r.judge(&won());
        assert_eq!(Records::read(&r.write()).write(), r.write());
        let odd = Records::read("time soon\nkills -4\nmark nonsense\nspotted 2\n\u{1f}\nmissions x");
        assert_eq!((odd.best[0], odd.best[1], odd.best[3], odd.earned.len(), odd.missions), (None, Some(2), None, 0, 0));
    }
    /// Like `saves_reach_the_disk` in settings.rs, and only with a folder of its own:
    /// `XDG_CONFIG_HOME=/tmp/null-records dev/test -v records_reach_the_disk`
    #[test]
    #[ignore = "writes files"]
    fn records_reach_the_disk() {
        if !std::env::var_os("XDG_CONFIG_HOME").is_some_and(|p| std::path::Path::new(&p).starts_with("/tmp")) {
            println!("nothing done: XDG_CONFIG_HOME is not below /tmp");
            return;
        }
        settings::keep("records", b"");
        let (mut r, mut g) = (Records::default(), won());
        r.follow(&g);
        r.follow(&g);
        assert!(settings::kept("records").unwrap().contains("missions 1\ntime 1000\n"), "counted once");
        // A new mission, and a better one, in a program that was started again.
        (g.won, g.tally.time) = (false, 700.);
        let mut r = Records::default();
        r.follow(&g);
        g.won = true;
        r.follow(&g);
        assert!(r.fresh.contains(&"time") && settings::kept("records").unwrap().contains("missions 2\ntime 700\n"));
    }
    #[test]
    fn the_page_tells_what_became_of_the_sleepers_and_what_mercy_paid() {
        let mut g = won();
        assert_eq!((sleepers(&g), ways(&g)[2].1.as_str()), (String::new(), "NOTHING"));
        (g.mercy.tied, g.mercy.woke) = (4, 1);
        assert_eq!(sleepers(&g), "4 BOUND   1 WOKE");
        g.mercy.woke = 0;
        assert_eq!(sleepers(&g), "4 BOUND");
        assert_eq!(paid((125, 0)), "125 CREDITS");
        assert_eq!(paid((225, 1)), "225 CREDITS   +1 SHARD");
        // Ten lines of numbers end above the line with the keys, also on the page without a verdict.
        assert!(394. + 8. + (COUNTS.len() + ways(&g).len()) as f32 * STEP + 2. < 672. - 16.);
    }
    #[test]
    fn the_way_into_the_tower_is_the_first_room_of_it() {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.b = crate::physics::body(START + Y * 0.02);
        crate::tests::run(&mut g, 0.6);
        assert!(g.tally.entry.is_none(), "the street is not the tower");
        let k = crate::cheats::PLACES.iter().position(|p| p.0 == "GENERATOR HALL").unwrap();
        g.teleport(k);
        crate::tests::run(&mut g, 0.6);
        assert_eq!(ways(&g)[0].1, "GENERATOR HALL");
        g.teleport(crate::cheats::PLACES.iter().position(|p| p.0 == "LOBBY").unwrap());
        crate::tests::run(&mut g, 0.6);
        assert_eq!(ways(&g)[0].1, "GENERATOR HALL", "the first one counts");
        assert!(g.tally.tested, "somebody who jumps from place to place has used a test function");
    }
}

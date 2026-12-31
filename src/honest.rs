//! The mission played honestly by script: three ways from the street to Voss and out, and nobody is
//! told to look away.
//!
//! The missions of missions.rs prove that doors, cards and endings fit together, but their guards
//! ignore the player. Here they do not, and nothing protects him. Whatever stops a script that
//! plays as a careful person would is either the script's fault or the level's, and the second
//! kind is what these tests are for.
use super::*;
use rehearsal::Rehearsal;

// SDL's numbers for the keys as they are set at first.
pub(super) const W: i32 = 26;
pub(super) const USE: i32 = 9;
pub(super) const BLADE: i32 = 27;
pub(super) const CROUCH: i32 = 224;
const SPRINT: i32 = 225;
pub(super) const GHOSTWIRE: i32 = 32;
pub(super) const RMB: i32 = keys::MOUSE + 3;
/// Added to the number of a camera where a person's number is expected.
const CAMERA: usize = 10000;
pub(super) const LMB: i32 = keys::MOUSE + 1;

/// The player of the script, and everything that went wrong for him: who noticed what, where.
pub(super) struct Play {
    pub r: Rehearsal<'static>,
    pub log: Vec<String>,
    minds: Vec<Mind>,
    seen: (i32, i32, i32),
}
impl Play {
    pub fn new() -> Self {
        let r = Rehearsal::new();
        let minds = r.g.guards.iter().map(|b| b.mind).collect();
        Self { r, log: Vec::new(), minds, seen: (0, 0, 0) }
    }
    /// One line for everybody who stopped doing his routine, and for every alarm.
    fn watch(&mut self) {
        let g = &self.r.g;
        let (e, w) = (g.eye(), g.scene());
        for (i, b) in g.guards.iter().enumerate() {
            if b.mind != self.minds[i] {
                if b.up() && b.mind != Mind::Routine {
                    let sight = if visible(&w, b.b.p + Y * 1.6, e) { "in sight" } else { "behind a wall" };
                    let line = format!("{:.0} s  {i} {:?} at {:.1?} is {:?}, the player {:.1} m away at {:.1?}, {sight}", g.tally.time, b.role, b.b.p, b.mind, (b.b.p - g.b.p).len(), g.b.p);
                    println!("  {line}");
                    self.log.push(line);
                }
                self.minds[i] = b.mind;
            }
        }
        let now = (g.tally.spotted, g.tally.alarms, g.tally.found);
        if now != self.seen {
            let line = format!("{:.0} s  spotted {} alarms {} found {} at {:.1?}: {}", g.tally.time, now.0, now.1, now.2, g.b.p, g.msg);
            println!("  {line}");
            self.log.push(line);
            self.seen = now;
        }
    }
    pub fn hold(&mut self, held: &[i32], seconds: f32) {
        self.r.hands(held);
        for _ in 0..(seconds * 60.).ceil() as usize {
            self.r.frame();
            self.watch();
        }
        self.r.hands(&[]);
    }
    pub fn look(&mut self, p: V) {
        let g = &mut self.r.g;
        let d = (p - g.eye()).unit();
        (g.yaw, g.pitch) = (d.0.atan2(-d.2), d.1.clamp(-1., 1.).asin().clamp(-1.52, 1.52));
    }
    /// Walk to `goal` the way guards would, with these keys held besides forward, and open what is
    /// in the way. False when it took too long or hurt too much.
    pub fn go(&mut self, goal: V, with: &[i32]) -> bool {
        let nav = &level().nav;
        let from = self.r.g.b.p;
        let Some(way) = nav.closest(from, goal).and_then(|end| nav.path(from, end)) else { return false };
        let keys: Vec<i32> = with.iter().copied().chain([W]).collect();
        for point in way {
            let (mut still, mut left) = (0, 60 * 30);
            loop {
                let g = &self.r.g;
                let to = point - g.b.p;
                if to.flat().len() < 0.35 && to.1.abs() < 1.2 {
                    break;
                }
                let before = g.b.p;
                self.look(V(point.0, self.r.g.eye().1, point.2));
                self.hold(&keys, 1. / 60.);
                still = if (self.r.g.b.p - before).flat().len() < 0.004 { still + 1 } else { 0 };
                if still == 10 {
                    self.hold(&[USE], 0.05);
                }
                if still > 45 {
                    self.hold(&[if left % 240 > 120 { 4 } else { 7 }], 0.35);
                    still = 0;
                }
                left -= 1;
                if left == 0 || self.r.g.hp <= 0. {
                    return false;
                }
            }
        }
        true
    }
    /// A Glitch to that point.
    pub fn glitch(&mut self, to: V) {
        self.look(to);
        self.hold(&[RMB], 0.3);
        self.hold(&[], 0.3);
    }
    /// Over the terrace and with a Glitch down to the pad in the east.
    pub fn leave(&mut self) -> bool {
        if !self.go(V(3., 20., -11.), &[]) {
            return false;
        }
        self.glitch(EXIT);
        self.hold(&[], 0.9);
        self.hold(&[USE], 0.05);
        self.hold(&[], 0.05);
        self.r.g.won
    }
    /// How fast the quickest pair of eyes would recognise the player if he were at `p` as he is now,
    /// and whose they are. A person can judge that: he sees where people stand and look.
    pub fn danger(&mut self, p: V) -> (f32, usize) {
        let g = &mut self.r.g;
        let real = g.b.p;
        g.b.p = p;
        let scene = g.scene();
        let mut worst = (0., 0);
        for i in 0..g.guards.len() {
            if g.guards[i].up() && !g.guards[i].dormant && (g.guards[i].b.p - p).len() < 40. {
                let mut n = g.notice(i, &scene);
                // Nobody careful stays in the open near a back that may turn at any moment.
                let b = &g.guards[i];
                if n == 0. && !b.civilian() && !g.waved_through(i) && (b.b.p - p).len() < 9. && (b.b.p.1 - p.1).abs() < 1.5 && visible(&scene, b.b.p + Y * 1.6, p + Y) {
                    n = 0.1;
                }
                if n > worst.0 {
                    worst = (n, i);
                }
            }
        }
        // Cameras: their cone as it points now, a little wider, because it keeps turning.
        let eye = g.eye();
        if !g.tolerated() {
            for i in 0..g.cams.len() {
                let to = eye - g.cams[i].p;
                if g.cam_live(i) && to.len() < if g.crouch { 8. } else { 11.5 } && g.cam_dir(i).dot(to.unit()) > 0.66 && visible(&scene, g.cams[i].p, eye) && worst.0 < 1. {
                    worst = (1., CAMERA + i);
                }
            }
        }
        g.b.p = real;
        worst
    }
    /// Walk to `goal` as somebody who does not want to be seen: around the places people look at,
    /// a step only when nobody would see it, back when somebody starts to look. `upright` is for
    /// the customer with a card, everybody else crouches. Who stood in the way for `patience`
    /// seconds is the error.
    pub fn sneak(&mut self, goal: V, upright: bool, patience: f32) -> Result<(), usize> {
        let nav = &level().nav;
        let keys: &[i32] = if upright { &[W] } else { &[W, CROUCH] };
        let rest: &[i32] = if upright { &[] } else { &[CROUCH] };
        let (mut waited, mut blocker, mut trail, mut left) = (0., 0, vec![self.r.g.b.p], 60 * 240);
        let end = nav.closest(self.r.g.b.p, goal).unwrap_or(goal);
        loop {
            let here = self.r.g.b.p;
            if (end - here).flat().len() < 0.5 && (end.1 - here.1).abs() < 1.2 {
                return Ok(());
            }
            let g = &self.r.g;
            let shun: Vec<(V, f32)> = g.guards.iter().enumerate().filter(|(i, b)| b.up() && !b.dormant && (b.b.p - here).len() < 30. && !(upright && g.waved_through(*i)))
                .map(|(_, b)| (b.b.p + b.face * 3., 3.5))
                .chain(g.cams.iter().enumerate().filter(|(i, _)| g.cam_live(*i) && !g.tolerated()).map(|(_, c)| (V(c.p.0, here.1, c.p.2) + c.face.flat().unit() * 4., 4.))).filter(|(p, r)| (p.1 - here.1).abs() < 3. && (*p - here).len() > *r + 0.5 && (*p - end).len() > *r + 0.5).collect();
            let way = nav.path_around(here, end, &shun).or_else(|| nav.path(here, end));
            let Some(point) = way.and_then(|w| w.into_iter().find(|p| (*p - here).flat().len() > 0.35 || (p.1 - here.1).abs() > 1.2)) else { return Err(0) };
            let ahead = here + (point - here).unit() * (point - here).len().min(1.2);
            let (now, next) = (self.danger(here), self.danger(ahead));
            if next.0 == 0. || (now.0 > 0. && next.0 < now.0) {
                self.look(V(point.0, self.r.g.eye().1, point.2));
                let before = self.r.g.b.p;
                self.hold(keys, 0.1);
                if (self.r.g.b.p - before).len() < 0.02 {
                    self.hold(&[USE], 0.05);
                    // The door says what it wants. Without the staff card, Ghostwire opens it.
                    if self.r.g.timer > 0. && self.r.g.msg.contains("HACK") {
                        let door = self.r.g.doors.iter().map(|d| d.shut.p).min_by(|a, b| (*a - here).len().total_cmp(&(*b - here).len())).unwrap();
                        self.look(door);
                        self.hold(&[GHOSTWIRE], 0.05);
                        self.hold(rest, 0.5);
                    }
                    self.hold(&[if left % 240 > 120 { 4 } else { 7 }], 0.2);
                }
                if now.0 == 0. {
                    trail.push(self.r.g.b.p);
                }
            } else if now.0 == 0. {
                self.hold(rest, 0.1);
                (waited, blocker) = (waited + 0.1, next.1);
            } else {
                // Somebody is beginning to look: back to where it was safe.
                let back = trail.pop().unwrap_or(here);
                self.look(V(back.0, self.r.g.eye().1, back.2));
                self.hold(keys, 0.1);
                (waited, blocker) = (waited + 0.1, now.1);
            }
            left -= 6;
            if waited > patience || left < 0 || self.r.g.hp <= 0. {
                return Err(blocker);
            }
        }
    }
    /// The same, and who stood in the way is written down.
    pub fn through(&mut self, goal: V) -> bool {
        match self.sneak(goal, false, 40.) {
            Ok(()) => true,
            Err(who) => {
                let (g, here) = (&self.r.g, self.r.g.b.p);
                let line = if who >= CAMERA {
                    format!("{:.0} s  cannot pass the camera at {:.1?}, the player at {here:.1?}", g.tally.time, g.cams[who - CAMERA].p)
                } else {
                    format!("{:.0} s  cannot pass {who} {:?} at {:.1?} facing {:.1?}, the player at {here:.1?}", g.tally.time, g.guards[who].role, g.guards[who].b.p, g.guards[who].face)
                };
                println!("  {line}");
                self.log.push(line);
                false
            }
        }
    }
    /// The loud way to `goal`: run, and whoever is armed, awake and in sight within 18 m is met,
    /// with the blade when close and with the launcher otherwise, as long as it has rounds.
    /// An armed man within 9 m is met before he has noticed anything: nobody loud runs past a rifle.
    pub fn fight_to(&mut self, goal: V) -> bool {
        let nav = &level().nav;
        for _ in 0..60 * 120 {
            let g = &self.r.g;
            if g.hp <= 0. {
                return false;
            }
            let (e, w, here) = (g.eye(), g.scene(), g.b.p);
            let foe = (1..g.guards.len()).filter(|&i| {
                let b = &g.guards[i];
                b.up() && !b.civilian() && !b.dormant && (b.mind != Mind::Routine || b.hostile() && (b.b.p - e).len() < 9.) && (b.b.p - e).len() < 18. && visible(&w, e, b.b.p + Y * 1.2)
            }).min_by(|&i, &j| (g.guards[i].b.p - e).len().total_cmp(&(g.guards[j].b.p - e).len()));
            if let Some(i) = foe {
                let b = &g.guards[i];
                let (far, chest) = ((b.b.p - e).len(), b.b.p + Y * b.size().1 * 1.3);
                self.look(chest);
                if far < 2.6 {
                    self.hold(&[BLADE], 0.05);
                    self.hold(&[W], 0.3);
                } else if let Some(round) = [0, 3, 5].into_iter().find(|r| self.r.g.ammo[*r] > 0 && here.1 < 24.) {
                    // Not on the top storey: its floor is glass over the lobby, and a round that goes astray opens it.
                    self.r.g.round = round;
                    self.hold(&[LMB], 0.05);
                    self.hold(&[], 0.1);
                    self.hold(&[W], 0.3);
                } else {
                    self.hold(&[W], 0.2);
                }
                continue;
            }
            let end = nav.closest(here, goal).unwrap_or(goal);
            if (end - here).flat().len() < 0.5 && (end.1 - here.1).abs() < 1.2 {
                return true;
            }
            let Some(point) = nav.path(here, end).and_then(|w| w.into_iter().find(|p| (*p - here).flat().len() > 0.35 || (p.1 - here.1).abs() > 1.2)) else { return false };
            self.look(V(point.0, self.r.g.eye().1, point.2));
            let before = self.r.g.b.p;
            self.hold(&[W], 0.1);
            if (self.r.g.b.p - before).len() < 0.02 {
                self.hold(&[USE], 0.05);
                if self.r.g.timer > 0. && self.r.g.msg.contains("HACK") {
                    let door = self.r.g.doors.iter().map(|d| d.shut.p).min_by(|a, b| (*a - here).len().total_cmp(&(*b - here).len())).unwrap();
                    self.look(door);
                    self.hold(&[GHOSTWIRE], 0.05);
                    self.hold(&[], 0.5);
                }
                self.hold(&[4], 0.2);
            }
        }
        false
    }
    pub fn state(&self) -> String {
        let g = &self.r.g;
        format!("at {:.1?} hp {:.0} flux {:.0}, {:.0} s, spotted {} alarms {} found {} kills {} subdued {} heat {}: {}", g.b.p, g.hp, g.energy, g.tally.time, g.tally.spotted, g.tally.alarms, g.tally.found, g.tally.kills, g.tally.subdued, g.heat, g.msg)
    }
}

/// `dev/test -v who_stands_where`: everybody with a weapon, storey by storey.
#[test]
#[ignore]
fn who_stands_where() {
    let g = Game::new();
    for (i, b) in g.guards.iter().enumerate() {
        if !b.civilian() {
            println!("{i:3} {:?} at {:.1?} faces {:.1?}", b.role, b.b.p, b.face);
        }
    }
}

/// Half a flight below the top storey, in the corner of the landing that cannot be seen from the door.
const LANDING: V = V(-16.3, 22.5, -67.6);

/// The quiet way that a new player is shown: crouched across the street to the card between the
/// candles, in through the front like a customer, up the stairwell in the west. Nobody is told to
/// look away, and nobody recognises him or rings an alarm.
fn as_a_customer_to_the_last_landing() -> Play {
    let mut a = Play::new();
    assert!(a.go(guest::CARD, &[CROUCH]), "not to the card: {}", a.state());
    a.look(guest::CARD);
    a.hold(&[USE], 0.05);
    a.hold(&[], 0.3);
    assert_eq!(a.r.g.pass, guest::Pass::Valid, "{}", a.state());
    for goal in [V(0., 0.3, -41.), V(8., 5., -40.), V(-15., 5., -64.)] {
        assert!(a.go(goal, &[]), "the customer did not get to {goal:?}: {}", a.state());
    }
    // A customer who walks is nobody's business: not one armed man has turned round for him.
    let armed: Vec<&String> = a.log.iter().filter(|l| !l.contains("Civilian")).collect();
    assert!(armed.is_empty(), "somebody minded a customer who walked: {armed:?}");
    // Behind the staff door the card means little: from here on he sneaks.
    assert!(a.through(LANDING), "not up the stairs: {} {:?}", a.state(), a.log);
    let g = &a.r.g;
    assert_eq!((g.tally.spotted, g.tally.alarms, g.tally.found, g.tally.kills, g.heat), (0, 0, 0, 0, 0), "{} {:?}", a.state(), a.log);
    assert!(g.hp == 100. && !g.tally.tested && !g.cheats.god && !g.cheats.unseen, "{}", a.state());
    a
}

/// (a) The ghost, as far as it goes without a test function: from the street to half a flight
/// below Voss, seen by nobody. In a little more than a minute.
#[test]
fn a_ghost_with_the_card_gets_to_the_stairs_below_voss_and_nobody_has_seen_him() {
    let a = as_a_customer_to_the_last_landing();
    assert!(a.r.g.tally.time < 120., "{}", a.state());
}

/// (b) The assassin. Voss walks his round with the Protector three steps behind him, and once in
/// every round he comes down these stairs. Whoever waits in the corner of the landing has him
/// within reach of the blade before the Protector is round the corner. Then the house is awake:
/// down one storey, over the bridge to the terrace of the vault, and with a Glitch to the pad.
#[test]
fn an_assassin_waits_on_the_stairs_for_voss_cuts_him_down_and_gets_out_alive() {
    let mut a = as_a_customer_to_the_last_landing();
    for _ in 0..60 * 20 * 5 {
        let p = a.r.g.guards[0].b.p;
        a.look(p + Y * 1.3);
        if (p - a.r.g.b.p).len() < 2.2 || a.r.g.hp <= 0. {
            break;
        }
        a.hold(&[CROUCH], 0.05);
    }
    // Until this moment it was a quiet night. His bodyguard may have seen the hood a second ago.
    let g = &a.r.g;
    assert_eq!((g.tally.alarms, g.tally.kills, g.heat), (0, 0, 0), "{} {:?}", a.state(), a.log);
    // One cut when it lands. When he flinches out of it, after him.
    for _ in 0..200 {
        let p = a.r.g.guards[0].b.p;
        a.look(p + Y * 1.3);
        if (p - a.r.g.b.p).len() < 2.2 {
            a.hold(&[BLADE], 0.05);
            a.hold(&[], 0.3);
        } else {
            a.hold(&[W], 0.05);
        }
        if a.r.g.fate == Fate::Killed || a.r.g.hp <= 0. {
            break;
        }
    }
    println!("Voss: {} m from the player, {}", (a.r.g.guards[0].b.p - a.r.g.b.p).len(), a.state());
    assert_eq!(a.r.g.fate, Fate::Killed, "{} {:?}", a.state(), a.log);
    assert!(a.leave(), "not out: {} {:?}", a.state(), &a.log[a.log.len().saturating_sub(6)..]);
    let g = &a.r.g;
    println!("out: {}", a.state());
    assert!(g.hp > 0. && g.tally.kills == 1 && !g.tally.tested, "{}", a.state());
}

/// (c) The loud way without protection: in through the front with launcher and blade, up the
/// stairwell, and whoever comes is met. It reaches the top storey alive and kills Voss there. It
/// does not get out: the script fights worse than any player and has a tenth of its health left by
/// then, and the two on the terrace of the vault are too much for that. `-v` tells how far it got.
#[test]
fn the_loud_way_without_protection_gets_to_voss_and_kills_him() {
    let mut a = Play::new();
    for goal in [V(0., 0., -12.), V(0., 0.3, -41.), V(8., 5., -40.), V(-15., 5., -64.), V(-15., 15., -64.), LANDING] {
        assert!(a.fight_to(goal), "not to {goal:?}: {}", a.state());
        println!("{goal:.0?}: {}", a.state());
    }
    let g = &a.r.g;
    assert!(g.tally.kills > 5 && g.heat > 0 && !g.tally.tested && !g.cheats.god, "{}", a.state());
    for _ in 0..6 {
        let v = a.r.g.guards[0].b.p;
        a.fight_to(v);
        let v = a.r.g.guards[0].b.p;
        if (v - a.r.g.b.p).len() < 2.6 {
            a.look(v + Y * 1.2);
            a.hold(&[BLADE], 0.05);
            a.hold(&[], 0.4);
        }
        if a.r.g.fate == Fate::Killed || a.r.g.hp <= 0. {
            break;
        }
    }
    assert!(a.r.g.fate == Fate::Killed && a.r.g.hp > 0., "{}", a.state());
    println!("Voss: {}", a.state());
    let out = a.fight_to(V(3., 20., -11.)) && a.leave();
    println!("out: {out} {}", a.state());
}

/// The other side of it: the same customer running through the lobby is looked at.
#[test]
fn a_customer_who_runs_through_the_lobby_draws_a_look_and_one_who_walks_does_not() {
    let mut a = Play::new();
    assert!(a.go(guest::CARD, &[CROUCH]), "not to the card: {}", a.state());
    a.look(guest::CARD);
    a.hold(&[USE], 0.05);
    a.hold(&[], 0.3);
    assert!(a.go(V(0., 0., -27.), &[]), "{}", a.state());
    assert!(a.log.iter().all(|l| l.contains("Civilian")), "{:?}", a.log);
    a.log.clear();
    assert!(a.go(V(0., 0.3, -41.), &[SPRINT]), "{}", a.state());
    println!("{:?}", a.log);
    assert!(a.log.iter().any(|l| l.contains("Guard") && l.contains("Suspicious")), "nobody looked: {:?}", a.log);
    assert_eq!(a.r.g.tally.alarms, 0, "{}", a.state());
}

/// The hops of the roof route: where to look, and the height one stands at afterwards.
const ROOFS: [(V, f32); 6] = [(V(0., 3.86, 12.), 4.), (V(0., 7.86, 6.), 8.), (V(-1.6, 11.86, 1.5), 12.), (V(-1., 15.86, -4.), 16.), (V(2., 17.86, -7.5), 18.), (V(2., 19.9, -11.), 20.)];

/// (d) The way of the ninja, as far as it goes honestly: six Glitches from the street to the terrace
/// of the vault in a quarter of a minute, behind the back of the man on the catwalk while he looks
/// along it, and the man on the terrace is cut down from behind before he has turned round.
/// The moment matters: five seconds earlier the catwalk is watched. `-v` tells every hop.
const VAULT_LENS: V = V(-4., 24., -14.);

#[test]
fn over_the_roofs_a_ninja_is_on_the_terrace_of_the_vault_unseen_and_takes_its_guard_from_behind() {
    let mut a = Play::new();
    // Until the man on the catwalk has walked to its far end.
    a.hold(&[], 6.);
    for (point, height) in ROOFS {
        a.hold(&[], if height < 17. { 0.4 } else { 0.05 });
        // Six Glitches and a Ghostwire are more than one charge: a breath on the ledge before the last.
        while a.r.g.energy < 26. {
            a.hold(&[], 0.1);
        }
        a.glitch(point);
        println!("{}", a.state());
        let g = &a.r.g;
        assert!((g.b.p.1 - height).abs() < 0.05, "{:?} instead of {height}: {}", g.b.p, a.state());
        assert_eq!((g.tally.spotted, g.tally.alarms), (0, 0), "{} {:?}", a.state(), a.log);
        // From the last roof below it: the camera above the vault looks at the ledge and at the
        // place where one comes up. Ghostwire puts it out for the seconds that matter.
        if height == 16. {
            let lens = a.r.g.cams.iter().map(|c| c.p).min_by(|p, q| (*p - VAULT_LENS).len().total_cmp(&(*q - VAULT_LENS).len())).unwrap();
            a.look(lens);
            a.hold(&[GHOSTWIRE], 0.05);
            a.hold(&[], 0.2);
            println!("wire: {}", a.state());
        }
    }
    let i = (1..a.r.g.guards.len()).filter(|&i| a.r.g.guards[i].role == Role::Guard).min_by(|&i, &j| (a.r.g.guards[i].b.p - a.r.g.b.p).len().total_cmp(&(a.r.g.guards[j].b.p - a.r.g.b.p).len())).unwrap();
    for _ in 0..80 {
        let p = a.r.g.guards[i].b.p;
        a.look(p + Y * 1.3);
        if !a.r.g.guards[i].up() || a.r.g.hp <= 0. {
            break;
        }
        if (p - a.r.g.b.p).len() < 2.2 {
            a.hold(&[BLADE], 0.05);
            a.hold(&[], 0.3);
        } else {
            // At a run: the camera above the vault looks at the place where one comes up.
            a.hold(&[W, SPRINT], 0.05);
        }
    }
    println!("{} {:?}", a.state(), a.log);
    let g = &a.r.g;
    assert!(!g.guards[i].up() && g.tally.kills == 1, "{} {:?}", a.state(), a.log);
    assert_eq!((g.tally.spotted, g.tally.alarms, g.heat), (0, 0, 0), "{} {:?}", a.state(), a.log);
    assert!(g.hp == 100. && g.tally.time < 20. && !g.tally.tested && !g.cheats.unseen, "{}", a.state());
}

/// What a ghost ending needs, in the order a customer would collect it: the three proofs, the
/// sender, then Voss.
const PROOFS: [(&str, V); 4] = [("records, first storey", V(-16.8, 5.8, -52.)), ("laboratory, second storey", V(13.5, 10.9, -53.)), ("sender, third storey", V(12.8, 16.2, -52.)), ("desk of Voss", V(1.5, 25.78, -62.))];

/// `dev/test -v how_far_a_ghost_gets`: the ghost ending tried honestly, stage by stage, and what
/// stood in the way at the first stage that failed. Not a rule yet: it does not get through.
/// As measured: the ledger in the records room and the dossier in the laboratory are his after
/// 90 s, seen by nobody. On the third storey the Enforcer in the corridor to the sender
/// recognises a sneaking man from three steps, with a turret looking down the same corridor,
/// and the eastern way up from the second storey ends at a staff door that this script does
/// not open. From the gallery there Voss himself can see down through the atrium.
#[test]
#[ignore]
fn how_far_a_ghost_gets() {
    let mut a = Play::new();
    assert!(a.go(guest::CARD, &[CROUCH]), "not to the card: {}", a.state());
    a.look(guest::CARD);
    a.hold(&[USE], 0.05);
    a.hold(&[], 0.3);
    for goal in [V(0., 0.3, -41.), V(8., 5., -40.)] {
        assert!(a.go(goal, &[]), "{}", a.state());
    }
    // As far as customers go he walks like one: sneaking in the offices is what gets a card cancelled.
    let walked = [Some(V(-8., 5., -52.)), Some(V(13.5, 10., -53.)), Some(V(-15., 5., -64.)), None];
    for ((name, at), first) in PROOFS.into_iter().zip(walked) {
        let got = first.is_none_or(|p| a.go(p, &[])) && a.through(at);
        a.look(at);
        a.hold(&[USE], 0.05);
        if a.r.g.reading.is_some() {
            a.hold(&[USE], 0.05);
        }
        a.hold(&[], 0.2);
        let g = &a.r.g;
        println!("{name}: reached {got}, proofs {}, exposed {}. {}", g.evidence.iter().filter(|e| **e).count(), g.exposed, a.state());
        for line in a.log.drain(..) {
            println!("    {line}");
        }
        if !got || a.r.g.hp <= 0. || a.r.g.tally.spotted > 0 || a.r.g.tally.alarms > 0 {
            println!("stopped here");
            return;
        }
    }
}

//! The whole mission from the first step to the landing pad, with real keys: three ways into
//! the tower, both endings, and everybody at their posts.
//!
//! Other tests walk single stretches through an empty building. These here find out whether
//! the stretches fit together: the card, the doors, the consoles, Voss and the way out.
use super::*;
use rehearsal::Rehearsal;

// SDL's numbers for the keys as they are set at first.
const W: i32 = 26;
const A: i32 = 4;
const D: i32 = 7;
const USE: i32 = 9;
const BLADE: i32 = 27;
const SUBDUE: i32 = 10;
const GHOSTWIRE: i32 = 32;
const RMB: i32 = keys::MOUSE + 3;

/// The player of the script, and what the display has said so far.
struct Agent(Rehearsal<'static>, Vec<String>);
impl Agent {
    fn new() -> Self {
        Self(Rehearsal::new(), Vec::new())
    }
    fn hold(&mut self, held: &[i32], seconds: f32) {
        self.0.hands(held);
        for _ in 0..(seconds * 60.).ceil() as usize {
            self.0.frame();
            // `dev/test -v to_the_long_ending` prints all of it, in the words of the player's own keys.
            let g = &self.0.g;
            for text in [&g.msg, &g.waypoint().map_or(String::new(), |w| format!("-> {}", w.1))] {
                let text = self.0.view.settings.keys.spell(text);
                if !text.is_empty() && self.1.iter().rev().take(2).all(|t| *t != text) {
                    println!("  at {:.0?} \"{text}\"", g.b.p);
                    self.1.push(text);
                }
            }
        }
        self.0.hands(&[]);
    }
    fn look(&mut self, p: V) {
        let g = &mut self.0.g;
        let d = (p - g.eye()).unit();
        (g.yaw, g.pitch) = (d.0.atan2(-d.2), d.1.clamp(-1., 1.).asin().clamp(-1.52, 1.52));
    }
    /// Walk as close to `goal` as guards could get, and open what is in the way.
    fn walk(&mut self, goal: V) {
        let nav = &level().nav;
        let from = self.0.g.b.p;
        let end = nav.closest(from, goal).unwrap_or_else(|| panic!("nobody can stand at {from:?}"));
        let way = nav.path(from, end).unwrap_or_else(|| panic!("no way from {from:?} to {goal:?}"));
        for point in way {
            let (mut still, mut left) = (0, 60 * 20);
            loop {
                let g = &self.0.g;
                let to = point - g.b.p;
                if to.flat().len() < 0.35 && to.1.abs() < 1.2 {
                    break;
                }
                let before = g.b.p;
                self.look(V(point.0, self.0.g.eye().1, point.2));
                self.hold(&[W], 1. / 60.);
                let g = &self.0.g;
                still = if (g.b.p - before).flat().len() < 0.008 { still + 1 } else { 0 };
                if still == 10 {
                    self.hold(&[USE], 0.05);
                    // What a card does not open, Ghostwire does.
                    if self.0.g.timer > 0. && self.0.g.msg.contains("HACK") {
                        let here = self.0.g.b.p;
                        let door = self.0.g.doors.iter().map(|d| d.shut.p).min_by(|a, b| (*a - here).len().total_cmp(&(*b - here).len())).unwrap();
                        self.0.g.energy = 100.;
                        self.look(door);
                        self.hold(&[GHOSTWIRE], 0.05);
                        self.hold(&[], 0.5);
                    }
                }
                // Around a door frame, or around somebody who stands in the way.
                if still > 45 {
                    self.hold(&[if left % 240 > 120 { A } else { D }], 0.35);
                    still = 0;
                }
                left -= 1;
                let g = &self.0.g;
                assert!(left > 0 && g.hp > 0., "stuck at {:?} on the way to {point:?}, in the end to {goal:?}: {} hp {}", g.b.p, g.msg, g.hp);
            }
        }
        self.0.hands(&[]);
    }
    /// Go there, look at it and press USE. A document is closed again.
    fn take(&mut self, at: V) {
        self.walk(at);
        self.look(at);
        self.hold(&[USE], 0.05);
        if self.0.g.reading.is_some() {
            self.hold(&[USE], 0.05);
        }
        self.hold(&[], 0.2);
    }
    /// Come up behind Voss and press this key.
    fn meet_voss(&mut self, key: i32) {
        for _ in 0..12 {
            let v = &self.0.g.guards[0];
            let (p, f) = (v.b.p, v.face.flat().unit());
            self.walk(p - f * 0.9);
            // The map knows a point every metre or so. The last step goes by eye.
            for _ in 0..40 {
                let to = self.0.g.guards[0].b.p - self.0.g.b.p;
                if to.len() > 2.6 || to.len() < 1.4 {
                    break;
                }
                self.look(self.0.g.guards[0].b.p + Y * 1.3);
                self.hold(&[W], 1. / 60.);
            }
            let v = &self.0.g.guards[0];
            let near = v.b.p - self.0.g.b.p;
            if near.len() < 1.6 {
                self.look(self.0.g.guards[0].b.p + Y * 1.3);
                self.hold(&[key], 0.05);
                self.hold(&[], 2.8);
            }
            if !self.0.g.guards[0].up() {
                return;
            }
        }
        let g = &self.0.g;
        panic!("Voss at {:?} is still {:?}, the player at {:?}: {}", g.guards[0].b.p, g.guards[0].mind, g.b.p, g.msg);
    }
    /// Over the terrace and with a Glitch down to the pad in the east.
    fn leave(&mut self) {
        self.walk(V(3., 20., -11.));
        self.0.g.energy = 100.;
        self.look(EXIT);
        self.hold(&[RMB], 0.4);
        self.hold(&[], 1.2);
        self.hold(&[USE], 0.05);
        self.hold(&[], 0.05);
        let g = &self.0.g;
        assert!(g.won && g.hp > 0., "not out: {:?} hp {} {}", g.b.p, g.hp, g.msg);
    }
    /// The proof from three storeys, the sender, a sleeping Voss and his link.
    fn expose(&mut self) {
        for (n, at) in [V(-16.8, 5.8, -52.), V(13.5, 10.9, -53.), V(1.5, 25.78, -62.)].into_iter().enumerate() {
            self.take(at);
            assert_eq!(self.0.g.evidence.iter().filter(|e| **e).count(), n + 1, "{}", self.0.g.msg);
        }
        self.take(V(12.8, 16.2, -52.));
        assert!(self.0.g.exposed, "{}", self.0.g.msg);
        self.meet_voss(SUBDUE);
        assert!(self.0.g.guards[0].sleep, "Voss is not asleep: {}", self.0.g.msg);
        let voss = self.0.g.guards[0].b.p;
        self.walk(voss);
        self.look(voss + Y * 0.1);
        self.hold(&[USE], 0.05);
        assert_eq!(self.0.g.fate, Fate::Severed, "{}", self.0.g.msg);
    }
}

/// Once the appointment card is found, its owner walks through the front doors and up to the
/// offices, and nobody minds. Before and after that nobody looks (a test function): the
/// guards at the checkpoint, and those on the way to Voss.
#[test]
fn a_customer_with_the_card_walks_in_and_kills_voss() {
    let mut a = Agent::new();
    a.0.g.toggle_unseen();
    a.take(guest::CARD);
    a.0.g.toggle_unseen();
    assert_eq!(a.0.g.pass, guest::Pass::Valid);
    a.walk(V(0., 0.3, -41.));
    a.walk(V(8., 5., -40.));
    let g = &a.0.g;
    assert!(g.pass == guest::Pass::Valid && g.tally.spotted == 0 && g.hp == 100., "{:?} seen {} hp {}", g.pass, g.tally.spotted, g.hp);
    a.0.g.toggle_unseen();
    a.meet_voss(BLADE);
    assert_eq!(a.0.g.fate, Fate::Killed);
    a.leave();
}

/// Down the stairs of the station, through the hall with the generator and into the
/// basement, then the long ending.
#[test]
fn from_the_station_through_the_generator_hall_to_the_long_ending() {
    let mut a = Agent::new();
    a.0.g.toggle_unseen();
    a.walk(V(-34., -6., -12.));
    a.take(V(3.6, -4.8, -36.4));
    assert!(!a.0.g.generator, "{}", a.0.g.msg);
    // Without power the sender is silent, so it goes on again.
    a.take(V(3.6, -4.8, -36.4));
    assert!(a.0.g.generator, "{}", a.0.g.msg);
    a.walk(V(0., 0.3, -41.));
    a.expose();
    a.leave();
}

/// From roof to roof with Glitch, over the terrace into the vault, and the long ending
/// from above.
#[test]
fn over_the_roofs_and_through_the_vault_to_the_long_ending() {
    let mut a = Agent::new();
    for (point, height) in [(V(0., 3.86, 12.), 4.), (V(0., 7.86, 6.), 8.), (V(-1.6, 11.86, 1.5), 12.), (V(-1., 15.86, -4.), 16.), (V(2., 17.86, -7.5), 18.), (V(2., 19.9, -11.), 20.)] {
        a.hold(&[], 0.9);
        a.look(point);
        a.hold(&[RMB], 0.3);
        a.hold(&[], 0.3);
        let g = &a.0.g;
        assert!((g.b.p.1 - height).abs() < 0.05 && g.hp > 0., "{:?} instead of {height}, hp {} flux {} {}", g.b.p, g.hp, g.energy, g.msg);
    }
    a.0.g.toggle_unseen();
    a.expose();
    a.leave();
}

/// The loud way: in through the front with nothing but blade and launcher, everybody awake, and
/// whoever comes is met. It cannot be lost, because the script fights worse than any player.
#[test]
fn the_loud_way_through_the_front_doors() {
    let mut a = Agent::new();
    a.0.g.toggle_god();
    let mut round = 0;
    // Not up to the penthouse: a stray shot breaks its glass floor, and this player does not see
    // the hole.
    for goal in [V(0., 0., -12.), V(0., 0.3, -41.), V(8., 5., -40.), V(0., 15., -40.)] {
        a.walk(goal);
        // Then everybody who is close enough to be a danger, one after the other.
        for _ in 0..60 {
            let (e, w) = (a.0.g.eye(), a.0.g.scene());
            let foe = (1..a.0.g.guards.len()).filter(|&i| {
                let b = &a.0.g.guards[i];
                b.up() && !b.civilian() && !b.dormant && (b.b.p - e).len() < 18. && visible(&w, e, b.b.p + Y * 1.2)
            }).min_by(|&i, &j| (a.0.g.guards[i].b.p - e).len().total_cmp(&(a.0.g.guards[j].b.p - e).len()));
            let Some(i) = foe else { break };
            let far = (a.0.g.guards[i].b.p - e).len();
            let chest = a.0.g.guards[i].b.p + Y * a.0.g.guards[i].size().1 * 1.3;
            a.look(chest);
            if far < 2.6 {
                a.hold(&[BLADE], 0.05);
                a.hold(&[], 0.3);
            } else {
                round += 1;
                a.0.g.round = [0, 3, 5][round % 3];
                a.0.g.ammo[a.0.g.round] = a.0.g.ammo[a.0.g.round].max(1);
                a.hold(&[keys::MOUSE + 1], 0.05);
                a.hold(&[], 0.1);
                a.hold(&[W], 0.4);
            }
        }
    }
    assert!(a.0.g.tally.kills > 5 && a.0.g.heat > 0, "{} kills, heat {}", a.0.g.tally.kills, a.0.g.heat);
    a.meet_voss(BLADE);
    a.leave();
}

/// The peaceful way through the west of the storey at 20 m, and nobody is told to look away: up
/// behind the guard there, crouched, the hold until he sleeps, over the shoulder, through the door
/// and half a flight up the stairs, down again, and on. The rooms to the east are no place for him:
/// the people at the desks there see him at once, and the west room alone is a metre too small.
#[test]
fn a_guard_is_put_to_sleep_carried_off_and_bound_and_a_minute_later_nobody_knows() {
    const CROUCH: i32 = 224;
    let mut a = Agent::new();
    let who = 59;
    let post = a.0.g.guards[who].b.p;
    assert!((post - V(-10., 20., -60.)).len() < 1., "the guard of this test has moved to {post:?}");
    a.0.g.b = body(V(-17., 20.03, -60.));
    for _ in 0..600 {
        let p = a.0.g.guards[who].b.p;
        if (p - a.0.g.b.p).len() < 1.3 {
            break;
        }
        a.look(p + Y * 1.3);
        a.hold(&[W, CROUCH], 1. / 60.);
    }
    let p = a.0.g.guards[who].b.p;
    a.look(p + Y * 1.3);
    a.hold(&[SUBDUE], 3.);
    let g = &a.0.g;
    assert!(g.guards[who].sleep, "he is {:?} at {:?}, the player at {:?}: {}", g.guards[who].mind, g.guards[who].b.p, g.b.p, g.msg);
    assert_eq!(g.mercy.dozing.len(), 1, "his dose has no clock");
    a.hold(&[], 1.5);
    let p = a.0.g.guards[who].b.p;
    a.look(p + Y * 0.2);
    a.hold(&[USE], 0.05);
    a.hold(&[], 0.8);
    assert_eq!(a.0.g.carry, Some(who), "not on the shoulder: {}", a.0.g.msg);
    // Half a storey up or down counts like eight metres.
    a.walk(V(-16.3, 22.5, -66.2));
    a.hold(&[USE], 0.05);
    a.hold(&[], 2.);
    let g = &a.0.g;
    assert!(g.carry.is_none() && g.mercy.bound == [who], "laid down {:.1} m away and not bound: {}", (g.guards[who].b.p - post).len(), g.msg);
    assert!(a.1.iter().any(|t| t.starts_with("BOUND")), "nobody said so: {:?}", a.1);
    // On, back to his post, and a minute of the night goes by. (After a minute and a half the patrol
    // from the storey above comes down these stairs and finds him: bound is not the same as hidden.)
    a.walk(V(-14., 20., -60.));
    a.hold(&[CROUCH], 60.);
    let g = &a.0.g;
    assert!(g.guards[who].sleep && g.hp == 100., "he got up, or it hurt: hp {} {}", g.hp, g.msg);
    assert_eq!((g.tally.spotted, g.tally.alarms, g.tally.found, g.tally.kills, g.tally.tested), (0, 0, 0, 0, false), "{}", g.msg);
    assert_eq!((g.tally.subdued, g.mercy.tied, g.mercy.woke), (1, 1, 0));
}

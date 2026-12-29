//! Walking in through the front door.
//!
//! Voss Neural buys memories, so it lets customers in at any hour. One of the
//! people in front of the tower left an appointment card between the candles.
//! Whoever carries it may walk about where customers walk: the street, the lobby,
//! the café, the offices and the front of the ward two floors up. Guards, cameras
//! and drones look at the card and not at the face.
//!
//! It only works for somebody who behaves like a customer. Crouching, running,
//! climbing on things or turning up behind a staff door is odd. People put up with
//! that for a few seconds, and say so. After that they look properly. Being
//! recognised, or setting off an alarm, ends the visit for good.
//!
//! The Retriever, the Warden and the Protector do not care about cards.
use super::*;
use chatter::Chat;

data! {
    /// The appointment card.
    enum Pass { Missing, Valid, Revoked }
}

/// What the people around make of the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// No card, or a place where it means nothing. The usual rules apply.
    Stranger,
    /// A customer with an appointment.
    Guest,
    /// A customer who runs, crouches or stands on the furniture.
    Odd,
    /// A customer behind a staff door.
    Astray,
}
use Standing::*;

/// Seconds that people put up with odd behaviour.
pub const PATIENCE: f32 = 6.;
/// Between the candles in front of the tower.
pub const CARD: V = V(-4.62, 0., -24.0);

/// Is this where customers go? Nothing for places without any customers.
fn public(p: V) -> Option<bool> {
    let V(x, y, z) = p;
    if z > -34. || x.abs() > 18. {
        // The street, but neither the alley, the roofs nor the other houses.
        return (y > -0.6 && y < 2.2 && (-21. ..31.5).contains(&x)).then_some(true);
    }
    if !(-0.2..29.).contains(&y) || z < -71. {
        return None;
    }
    // Lobby, offices and labs. South of the back rooms, or in front of the lift,
    // and not in the rooms on the west side: security, records and cells.
    let hall = z > -62.1 || x > 14. && z > -66.1;
    let west = x < -8.9 && z < -45.9 && z > -58.1;
    Some(y < 14.5 && hall && !west)
}

impl Game {
    /// How the player looks to somebody who has not recognised them.
    pub fn standing(&self) -> Standing {
        if self.pass != Pass::Valid || self.alarm > 0. || self.menace > 0. {
            return Stranger;
        }
        if self.carry.is_some() || self.grab.is_some() || self.block || self.slash > 0. {
            return Stranger;
        }
        let Some(welcome) = public(self.b.p) else {
            return Stranger;
        };
        if !welcome {
            return Astray;
        }
        // The floor below, to notice somebody on a desk or a duct.
        let floor = FLOOR.iter().copied().chain([0.]).filter(|f| *f < self.b.p.1 + 0.05).fold(-9., f32::max);
        let normal = !self.crouch && self.b.ground && self.b.p.1 - floor < 0.75 && self.b.v.flat().len() < 5.8;
        if normal { Guest } else { Odd }
    }
    /// Does this character let the player pass? Only while nothing has happened.
    pub fn waved_through(&self, i: usize) -> bool {
        let g = &self.guards[i];
        let fooled = !matches!(g.role, Role::Hunter | Role::Warden | Role::Protector);
        fooled && !matches!(g.mind, Mind::Combat | Mind::Search) && self.tolerated()
    }
    /// The same for cameras.
    pub fn tolerated(&self) -> bool {
        match self.standing() {
            Stranger => false,
            Guest => true,
            Odd | Astray => self.patience > 0.,
        }
    }
    /// Whoever has just told the customer off keeps an eye on them until they behave.
    pub fn minding(&self, i: usize) -> bool {
        let g = &self.guards[i];
        g.hush > 0.
            && !self.cheats.unseen
            && g.role.stats().sight > 0.
            && matches!(self.standing(), Odd | Astray)
            && (g.b.p - self.b.p).len() < 12.
            && visible(&self.w, g.head(), self.eye())
    }
    /// Somebody looked properly.
    pub fn revoke(&mut self) {
        if self.pass == Pass::Valid {
            self.pass = Pass::Revoked;
            self.say("APPOINTMENT CANCELLED   /   YOUR CARD IS WORTHLESS NOW");
        }
    }

    /// Lose or regain the patience of whoever is watching, and let people speak to
    /// the customer. Runs every tick.
    pub fn receive(&mut self, dt: f32) {
        if self.pass != Pass::Valid {
            return;
        }
        let standing = self.standing();
        if standing == Guest {
            self.patience = (self.patience + dt).min(PATIENCE);
        }
        if standing == Stranger || !self.beat.is_multiple_of(10) {
            return;
        }
        let eye = self.eye();
        // Who is close enough to say something, nearest first.
        let mut near: Vec<(f32, usize)> = (0..self.guards.len())
            .filter_map(|i| {
                let g = &self.guards[i];
                let to = eye - g.head();
                let far = to.len();
                let looks = g.face.dot(to.flat().unit()) > -0.1 || far < 1.6;
                (far < 14. && to.1.abs() < 2.5 && looks && self.at_ease(i)).then_some((far, i))
            })
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.retain(|&(_, i)| visible(&self.w, self.guards[i].head(), eye));
        let speaks = |g: &Guard| !g.machine() && matches!(g.role, Role::Guard | Role::Enforcer);
        if standing != Guest {
            // Only what somebody sees counts.
            if near.iter().any(|&(_, i)| self.guards[i].hostile()) {
                self.patience = (self.patience - dt * 10.).max(0.);
            }
            let who = near.iter().find(|(far, i)| *far < 11. && speaks(&self.guards[*i])).map(|n| n.1);
            if let Some(i) = who.filter(|&i| self.guards[i].hush <= 0. && self.on_air.is_none()) {
                self.guards[i].hush = 9.;
                self.address(i, if standing == Astray { "guest.astray" } else { "guest.odd" }, None);
            }
            return;
        }
        if self.chat.is_some() || self.on_air.is_some() {
            return;
        }
        // Three people were told to expect somebody.
        for (name, role, place, reach) in [
            ("guest.desk", Role::Civilian, V(0., 0.3, -44.7), 5.5),
            ("guest.doctor", Role::Scientist, V(12.2, 10., -51.), 4.5),
            ("guest.door", Role::Guard, V(-2.6, 0., -32.6), 4.),
        ] {
            let n = chatter::scene(name);
            if self.told.contains(&n) {
                continue;
            }
            let host = near.iter().find(|(far, i)| {
                let g = &self.guards[*i];
                *far < reach && g.role == role && (g.b.p - place).len() < 1.5
            });
            if let Some(&(_, i)) = host {
                self.told.push(n);
                return self.address(i, name, Some(0));
            }
        }
        // Everybody else has something to say in passing.
        let passing = near.iter().find(|(far, i)| *far < 2.3 && speaks(&self.guards[*i]) && self.guards[*i].hush <= 0.);
        if let Some(&(_, i)) = passing {
            self.guards[i].hush = 60.;
            self.address(i, "guest.passing", None);
        }
    }
    /// Turn to the player and say something: the whole scene, or any line of it.
    pub fn address(&mut self, i: usize, name: &str, from: Option<usize>) {
        let scene = chatter::scene(name);
        let line = from.unwrap_or(self.beat as usize / 10 % chatter::script()[scene].lines.len());
        self.next_line(Chat { scene, line, left: 0., cast: vec![i] });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::run;

    /// Somebody in the lobby who looks at the player from five metres away.
    fn lobby(pass: Pass) -> (Game, usize) {
        let mut g = Game::new();
        g.menu = false;
        g.no_radio();
        g.b.p = V(0., FLOOR[0], -40.);
        g.b.ground = true;
        g.light = 1.;
        g.pass = pass;
        let i = g.guards.iter().position(|b| b.role == Role::Guard).unwrap();
        g.guards[i].b.p = g.b.p + V(0., 0., 4.);
        g.guards[i].home = g.guards[i].b.p;
        g.guards[i].face = Z * -1.;
        (g, i)
    }
    #[test]
    fn a_customer_is_left_alone_and_a_stranger_is_not() {
        let (g, i) = lobby(Pass::Missing);
        assert!(g.notice(i, &g.w) > 0.5);
        let (mut g, i) = lobby(Pass::Valid);
        g.patience = PATIENCE;
        assert_eq!(g.standing(), Guest);
        assert_eq!(g.notice(i, &g.w), 0.);
        // A few seconds of nonsense are forgiven, and then they are not.
        g.crouch = true;
        assert_eq!(g.standing(), Odd);
        assert_eq!(g.notice(i, &g.w), 0.);
        g.patience = 0.;
        assert!(g.notice(i, &g.w) > 0.1);
        // Nobody with a weapon has an appointment.
        g.crouch = false;
        g.menace = 1.;
        assert_eq!(g.standing(), Stranger);
        g.menace = 0.;
        g.guards[i].role = Role::Warden;
        assert!(g.notice(i, &g.w) > 0.1);
    }
    #[test]
    fn customers_have_no_business_behind_the_scenes() {
        for (p, expected) in [
            (V(0., 0., -28.), Some(true)),
            (V(-25., 0., -40.), None),
            (V(13., FLOOR[0], -52.), Some(true)),
            (V(-14., FLOOR[0], -52.), Some(false)),
            (V(0., FLOOR[0], -66.), Some(false)),
            (V(16., FLOOR[2], -64.), Some(true)),
            (V(-14., FLOOR[2], -52.), Some(false)),
            (V(0., FLOOR[3], -40.), Some(false)),
            (V(0., FLOOR[5], -50.), Some(false)),
            (V(0., UNDER, -50.), None),
        ] {
            assert_eq!(public(p), expected, "{p:?}");
        }
    }
    /// They warn first. Whoever stays is recognised, and that is the end of it.
    #[test]
    fn a_warning_comes_before_the_alarm() {
        let (mut g, _) = lobby(Pass::Valid);
        g.patience = PATIENCE;
        // Into the security room, where somebody works.
        g.b.p = V(-13.2, FLOOR[0], -52.);
        let i = g.guards.iter().position(|b| b.role == Role::Guard && (b.b.p - V(-15.4, FLOOR[0], -52.)).len() < 1.).unwrap();
        g.guards[i].face = X;
        run(&mut g, 1.);
        assert!(g.speech.iter().any(|s| s.1.starts_with("GUARD: ")), "nobody said anything");
        assert_eq!(g.pass, Pass::Valid);
        for _ in 0..30 {
            run(&mut g, 0.5);
            g.hp = 100.;
        }
        assert_eq!(g.pass, Pass::Revoked);
        assert!(g.guards[i].mind != Mind::Routine);
    }
    /// From the candles to the ward, on foot, through everybody's field of view.
    #[test]
    fn the_whole_visit_goes_unremarked() {
        let l = level();
        let card = l.loot.iter().find(|i| i.item == Item::Pass).expect("no appointment card");
        assert!((card.p - CARD).len() < 0.2);
        let mut g = Game::new();
        g.menu = false;
        g.no_radio();
        g.pass = Pass::Valid;
        g.patience = PATIENCE;
        for goal in [V(0., 0., -31.), V(0., FLOOR[0], -40.), V(3., FLOOR[0], -42.8), V(13., FLOOR[0], -50.), V(16., FLOOR[0], -61.)] {
            // Appear there, as after a short walk, and stay for a moment.
            g.b = body(goal);
            g.b.ground = true;
            run(&mut g, 4.);
            assert_eq!(g.tally.spotted, 0, "recognised at {goal:?}");
            assert_eq!(g.alarm, 0., "alarm at {goal:?}");
            assert!(g.guards.iter().all(|b| b.mind != Mind::Combat));
        }
        assert_eq!(g.pass, Pass::Valid);
        // The receptionist had been told.
        assert!(g.told.contains(&chatter::scene("guest.desk")));
    }
}

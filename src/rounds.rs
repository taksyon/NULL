//! The launcher's unusual rounds. The plain ones are in combat.rs.
//!
//! * `TAG` sticks to somebody and shows them through walls, or to a surface, where
//!   it listens and shows whoever comes near.
//! * `GLUE` bursts into foam. It holds boots, jams doors, blinds cameras and
//!   smothers fire.
//! * `HOOK` fires a line. It fetches crates, things and people, and pulls the
//!   player to anything too heavy to come.
use super::*;

/// Seconds a tagged person stays visible, and a listening post keeps working.
const TAGGED: f32 = 120.;
const LISTENS: f32 = 30.;
/// How far a listening post hears, and seconds between its pulses.
const HEARS: f32 = 11.;
pub const PULSE: f32 = 2.;
/// Foam: seconds until it crumbles, how wide a patch is, how long boots stick.
const FOAM: f32 = 45.;
pub const PATCH: f32 = 0.95;
const STUCK: f32 = 7.;
/// The line: longest shot, speed of the reel, and seconds before it gives up.
const LINE: f32 = 32.;
const REEL: f32 = 14.;
const PATIENCE: f32 = 2.8;

impl Game {
    /// One of these three rounds has hit something, `t` metres away.
    pub fn special(&mut self, w: &[Block], e: V, d: V, t: f32, who: Option<usize>) {
        let at = e + d * (t - 0.04);
        match self.round {
            TAG => self.tag(at, t, who),
            GLUE => self.foam_up(at, t, who),
            _ => self.hook(w, e, d, t, who),
        }
    }

    fn tag(&mut self, at: V, t: f32, who: Option<usize>) {
        self.sounds.push(Cue::Switch);
        if let Some(i) = who {
            self.guards[i].marked = TAGGED;
            self.say("TAGGED   /   VISIBLE THROUGH WALLS");
        } else if t < 80. {
            self.pings.push((at, LISTENS));
            self.say("LISTENING POST   /   SHOWS WHO COMES NEAR");
        }
    }

    fn foam_up(&mut self, at: V, t: f32, who: Option<usize>) {
        if t >= 80. {
            return;
        }
        self.sounds.push(Cue::Glue(at));
        for i in 0..36 {
            let a = i as f32 * 2.4;
            let out = V(a.sin(), 0.5 + 0.5 * (a * 1.7).cos(), a.cos()) * (1.2 + 0.9 * (a * 3.1).sin());
            self.fx.push((at, out, 0.3, GLUE_COLOR));
        }
        // It runs down to the floor, unless it stuck to a wall higher up.
        let mut spot = at;
        if let Some(i) = who {
            let g = &mut self.guards[i];
            spot = g.b.p;
            if g.machine() {
                g.stun = g.stun.max(9.);
                self.say("ROTORS JAMMED");
            } else {
                g.glued = STUCK + 5.;
                self.say("STUCK   /   IT WILL NOT HOLD FOREVER");
            }
        } else {
            let drop = wall(&self.w, at + Y * 0.05, Y * -1.);
            if drop < 0.7 {
                spot.1 = at.1 + 0.05 - drop;
            }
        }
        for c in self.cams.iter_mut().filter(|c| (c.p - at).len() < 1.2) {
            c.off = c.off.max(FOAM);
            c.mine = 0.;
            self.msg = "CAMERA BLINDED".into();
            self.timer = 2.;
        }
        self.fires.retain(|f| f.gap(at) > 1.6);
        self.foam.push((spot, FOAM));
        if self.foam.len() > 6 {
            self.foam.remove(0);
        }
    }

    /// Is this moving door held by foam?
    pub fn foamed(&self, door: &Block) -> bool {
        self.foam.iter().any(|(p, _)| {
            let d = (*p - door.p).abs() - door.h;
            V(d.0.max(0.), d.1.max(0.), d.2.max(0.)).len() < 0.45
        })
    }

    fn hook(&mut self, w: &[Block], e: V, d: V, t: f32, who: Option<usize>) {
        if t > LINE {
            // The line stops short and can be used again.
            self.ammo[HOOK] += 1;
            self.say("OUT OF REACH");
            return;
        }
        self.sounds.push(Cue::Reel);
        let home = self.b.p;
        if let Some(i) = who {
            let g = &mut self.guards[i];
            let heavy = matches!(g.role, Role::Enforcer | Role::Turret) || g.boss;
            if !heavy {
                // Off their feet and across the room.
                let to = home - g.b.p;
                g.b.v = to.flat().unit() * (2. + to.len() * 1.6).min(13.) + Y * (4.2 + to.1.clamp(-2., 5.));
                g.b.ground = false;
                g.stun = g.stun.max(2.4);
                g.glued = 0.;
                (g.alert, g.known) = (1., home);
                self.say("REELED IN   /   STRIKE NOW");
                return;
            }
        }
        // Small things come along: a card through the bars, a crystal off a ledge.
        let along = |p: V| (p - e).dot(d);
        let item = (0..self.loot.len())
            .filter(|&i| {
                let p = self.loot[i].p + Y * 0.3;
                along(p) > 0.6 && along(p) < t + 0.6 && (e + d * along(p) - p).len() < 0.45
            })
            .min_by(|a, b| along(self.loot[*a].p).total_cmp(&along(self.loot[*b].p)));
        if let Some(i) = item {
            self.loot[i].p = home + d.flat().unit() * 0.55 + Y * 0.05;
            self.say("FETCHED");
            return;
        }
        if let Some(b) = self.boxes.iter_mut().find(|b| (bounds(b.p, BOX).ray(e, d) - t).abs() < 0.02) {
            let to = home - b.p;
            b.v = to.flat().unit() * (3. + to.len() * 1.2).min(11.) + Y * 3.5;
            return;
        }
        if who.is_none() && w.iter().any(|b| b.kind == Kind::City && (b.ray(e, d) - t).abs() < 0.001) {
            self.say("NOTHING TO HOLD ON TO");
            return;
        }
        self.noise.push((home, 6.));
        self.mantle = None;
        self.reel = Some((e + d * t, PATIENCE));
    }

    /// Pull the player along the line. Part of `walk`.
    pub fn reeling(&mut self, dt: f32, ahead: V, letting_go: bool, w: &[Block]) {
        let Some((to, left)) = self.reel else { return };
        let d = to - (self.b.p + Y * 1.1);
        let snagged = left < PATIENCE - 0.25 && self.b.v.len() < 3.;
        if d.len() > 1. && left > 0. && !snagged && !letting_go {
            // The upward part cancels gravity.
            self.b.v = d.unit() * REEL + Y * (22. * dt);
            self.b.ground = false;
            self.reel = Some((to, left - dt));
            return;
        }
        self.reel = None;
        self.b.v = self.b.v * 0.3 + Y * 4.4;
        self.jump_buffer = 0.;
        // Straight on over the edge, if this is one.
        self.mantle = mantle_goal(self.b.p, ahead, w);
        if let Some((goal, _)) = self.mantle {
            self.sounds.push(Cue::Mantle);
            self.grab_ledge(goal, ahead, w);
        }
    }

    /// Foam that holds boots, and posts that listen. Called every tick.
    pub fn leftovers(&mut self, dt: f32) {
        let mut heard = Vec::new();
        for (p, left) in &mut self.pings {
            let beats = |t: f32| (t / PULSE).ceil() as i32;
            if beats(*left) != beats(*left - dt) {
                heard.push(*p);
            }
            *left -= dt;
        }
        self.pings.retain(|p| p.1 > 0.);
        for at in heard {
            for g in self.guards.iter_mut().filter(|g| g.up() && (g.b.p + Y - at).len() < HEARS) {
                g.marked = g.marked.max(PULSE + 0.4);
            }
        }
        for f in &mut self.foam {
            f.1 -= dt;
        }
        self.foam.retain(|f| f.1 > 0.);
        for i in 0..self.guards.len() {
            let g = &mut self.guards[i];
            if g.glued > 0. {
                g.glued -= dt;
                if g.glued <= 0. {
                    // A few steps' grace, or the same patch would catch them again.
                    g.glued = -5.;
                    let at = g.b.p;
                    self.sounds.push(Cue::Unglue(at));
                }
            } else if g.glued < 0. {
                g.glued = (g.glued + dt).min(0.);
            } else if g.up() && !g.machine() && g.b.ground {
                let at = g.b.p;
                let caught = self.foam.iter().any(|(p, _)| (*p - at).flat().len() < PATCH && (p.1 - at.1).abs() < 0.5);
                if caught {
                    g.glued = STUCK;
                    g.focus = at;
                    g.attention = 2.;
                    if g.mind == Mind::Routine {
                        self.think(i, Mind::Suspicious);
                    }
                    self.sounds.push(Cue::Glue(at));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const NONE: [u8; 512] = [0; 512];

    /// The player on the lab gallery, everybody else asleep but one guard.
    fn range(round: usize) -> (Game, usize) {
        let mut g = Game::new();
        g.menu = false;
        let i = g.guards.iter().position(|b| b.role == Role::Guard).unwrap();
        for (j, b) in g.guards.iter_mut().enumerate() {
            (b.sleep, b.found, b.missed) = (j != i, true, true);
        }
        for c in &mut g.cams {
            c.off = 9999.;
        }
        g.round = round;
        g.b.p = V(-6., 10., -60.);
        g.b.ground = true;
        g.guards[i].b.p = V(2., 10., -60.);
        g.guards[i].face = X;
        (g, i)
    }
    fn look(g: &mut Game, at: V) {
        let d = (at - g.eye()).unit();
        (g.yaw, g.pitch) = (d.0.atan2(-d.2), d.1.asin());
    }

    #[test]
    fn tags_show_people_and_posts_show_whoever_comes_near() {
        let (mut g, i) = range(TAG);
        look(&mut g, V(2., 11., -60.));
        g.attack(false);
        assert!(g.guards[i].marked > 100. && g.guards[i].hp == 1 && g.pings.is_empty());
        let (mut g, i) = range(TAG);
        look(&mut g, V(0., 10., -60.));
        g.attack(false);
        assert_eq!(g.pings.len(), 1);
        for _ in 0..300 {
            g.leftovers(1. / 120.);
        }
        assert!(g.guards[i].marked > 0.);
    }

    #[test]
    fn foam_holds_boots_and_doors_until_it_crumbles() {
        let (mut g, i) = range(GLUE);
        look(&mut g, V(2., 11., -60.));
        g.attack(false);
        assert!(g.guards[i].glued > 5. && g.guards[i].hp == 1 && g.foam.len() == 1);
        g.cloak = 1e9;
        g.think(i, Mind::Investigate);
        g.guards[i].known = V(7., 10., -60.);
        let start = g.guards[i].b.p;
        for _ in 0..240 {
            g.tick(1. / 120., &NONE);
        }
        assert!((g.guards[i].b.p - start).flat().len() < 0.1, "walked off with foam on the boots");
        // A door with foam on it does not move.
        let k = g.doors.iter().position(|d| d.lock == Lock::Free).unwrap();
        let shut = g.doors[k].shut;
        g.foam.push((shut.p, 3.));
        g.push_door(k);
        for _ in 0..120 {
            g.tick(1. / 120., &NONE);
        }
        assert_eq!(g.doors[k].open, 0.);
        for _ in 0..300 {
            g.tick(1. / 120., &NONE);
        }
        g.push_door(k);
        for _ in 0..60 {
            g.tick(1. / 120., &NONE);
        }
        assert!(g.doors[k].open > 0.5, "still stuck after the foam is gone");
    }

    #[test]
    fn the_line_fetches_people_and_things_and_pulls_the_player() {
        let (mut g, i) = range(HOOK);
        look(&mut g, V(2., 11., -60.));
        g.attack(false);
        for _ in 0..90 {
            g.tick(1. / 120., &NONE);
        }
        assert!((g.guards[i].b.p - g.b.p).len() < 4., "only came to {:?}", g.guards[i].b.p);
        // A thing on the floor.
        let (mut g, _) = range(HOOK);
        g.loot.push(Loot { p: V(-1., 10., -60.), item: Item::Card, id: 0 });
        look(&mut g, V(-1., 10.3, -60.));
        g.attack(false);
        assert!((g.loot.last().unwrap().p - g.b.p).len() < 1.);
        // Along the corridor, and up onto a crate.
        let (mut g, i) = range(HOOK);
        g.guards[i].sleep = true;
        g.guards[i].b.p = V(-40., 0., 0.);
        let from = g.b.p;
        look(&mut g, V(6., 10., -60.));
        g.attack(false);
        assert!(g.reel.is_some());
        for _ in 0..240 {
            g.tick(1. / 120., &NONE);
        }
        assert!(g.reel.is_none() && (g.b.p - from).len() > 8., "moved to {:?}", g.b.p);
        assert!(g.hp > 99., "the landing hurts");
    }
}

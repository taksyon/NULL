//! What hijacked cameras see for the player.
//!
//! A camera taken over with Ghostwire works for the player until the hijack runs
//! out (`Cam::mine`). All that time it tells who is in front of it, and those people
//! show through walls. Nobody has to look through the camera for that. Whoever
//! leaves its sight stays behind as a ghost for three seconds, where they were seen
//! last. sights.rs draws the figures, feed.rs the words and numbers.
use super::*;

/// How far a camera can make somebody out, in metres.
pub const REACH: f32 = 22.;
/// Its microphone also hears who is this close in the same room, even behind a desk.
const NEAR: f32 = 7.;
/// Seconds a ghost stays after the camera lost somebody.
pub const LINGER: f32 = 3.;
/// Lines of sight tested per step. Each one looks at every solid of the level, so
/// people take turns and everybody comes up several times a second.
const RAYS: usize = 4;

data! {
    /// How somebody is doing, which decides the colour.
    #[derive(Default)]
    enum Mood { #[default] Calm, Wary, Hostile, Civil, Target, Out, Dead }
}
impl Mood {
    pub fn of(g: &Guard) -> Self {
        match g.mind {
            _ if g.hp <= 0 => Mood::Dead,
            _ if g.sleep => Mood::Out,
            _ if g.boss => Mood::Target,
            _ if g.civilian() => Mood::Civil,
            _ if g.turned > 0. => Mood::Calm,
            Mind::Combat => Mood::Hostile,
            Mind::Suspicious | Mind::Investigate | Mind::Search => Mood::Wary,
            _ => Mood::Calm,
        }
    }
    pub fn color(self) -> u32 {
        match self {
            Mood::Calm => 0x4fd8f2,
            Mood::Wary => 0xffb23e,
            Mood::Hostile => 0xff4668,
            Mood::Civil => 0xc9d2dc,
            Mood::Target => 0xffc95c,
            Mood::Out => 0x3f6fc4,
            Mood::Dead => 0x4a5f92,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Mood::Calm => "ROUTINE",
            Mood::Wary => "SUSPICIOUS",
            Mood::Hostile => "HOSTILE",
            Mood::Civil => "NO THREAT",
            Mood::Target => "TARGET",
            Mood::Out => "UNCONSCIOUS",
            Mood::Dead => "NO PULSE",
        }
    }
}
data! {
    /// What the cameras know about one character. In the order of `Game::guards`.
    #[derive(Default)]
    struct Sight {
        /// The camera that sees them right now.
        by: Option<usize>,
        /// Seconds left of the figure, `LINGER` while somebody is in sight.
        left: f32,
        /// Eases in, so that figures do not pop up.
        shown: f32,
        /// 1 when something is between them and the player's eyes. Also eased.
        behind: f32,
        hidden: bool,
        /// Where and how they were seen last.
        p: V,
        face: V,
        motion: Motion,
        mood: Mood,
        /// 0 standing still, 1 at a run.
        haste: f32,
    }
}
impl Sight {
    /// How much of the figure is there, 0..1.
    pub fn glow(&self) -> f32 {
        self.shown * (self.left / LINGER).clamp(0., 1.)
    }
    /// How brightly it is drawn. Bodies on the floor are dimmer.
    pub fn light(&self) -> f32 {
        if matches!(self.mood, Mood::Out | Mood::Dead) { 0.62 } else { 1. }
    }
}

impl Game {
    /// The camera belongs to the player and works.
    pub fn cam_ours(&self, i: usize) -> bool {
        self.cams.get(i).is_some_and(|c| !c.dead && c.mine > 0. && self.live(c.circuit))
    }
    /// How many cameras are watching for the player, how many people they see, and
    /// the seconds until the first of them is lost.
    pub fn eyes(&self) -> (usize, usize, f32) {
        let ours = (0..self.cams.len()).filter(|&i| self.cam_ours(i));
        let (n, left) = ours.fold((0, 9999f32), |(n, t), i| (n + 1, t.min(self.cams[i].mine)));
        (n, self.sights.iter().filter(|s| s.by.is_some()).count(), left)
    }
    /// Can camera `i` make out character `j`? Counts the lines of sight it needed.
    fn covers(&self, i: usize, j: usize, scene: &[Block], rays: &mut usize) -> bool {
        let (o, g) = (self.cams[i].p, &self.guards[j]);
        // A body on the floor has nothing sticking up, so aim lower there.
        let chest = g.b.p + Y * if g.up() { g.size().1 } else { 0.25 };
        let far = (chest - o).len();
        if far > REACH {
            return false;
        }
        if far < NEAR {
            // Streets and yards are no rooms.
            let room = self.zone_at(o).filter(|z| z.open < 0.5);
            if room.is_some_and(|z| z.holds(chest)) {
                return true;
            }
        }
        *rays += 1;
        if visible(scene, o, chest) {
            return true;
        }
        if !g.up() {
            return false;
        }
        *rays += 1;
        visible(scene, o, g.head())
    }
    /// One step of all hijacked cameras.
    pub fn overwatch(&mut self, dt: f32, scene: &[Block]) {
        self.tuned += dt;
        // Back from a camera, however that ended: the player's head has not moved.
        if self.remote.is_none() {
            if let Some((yaw, pitch)) = self.gaze.take() {
                (self.yaw, self.pitch) = (yaw, pitch);
            }
        }
        for c in &mut self.cams {
            c.mine = (c.mine - dt).max(0.);
        }
        self.sights.resize(self.guards.len(), Sight::default());
        let ours: Vec<usize> = (0..self.cams.len()).filter(|&i| self.cam_ours(i)).collect();
        if ours.is_empty() && self.sights.iter().all(|s| s.left <= 0.) {
            return;
        }
        // A few people per step, always going on where the last step stopped.
        let mut rays = 0;
        for _ in 0..self.guards.len() {
            if ours.is_empty() || rays >= RAYS {
                break;
            }
            self.turn = (self.turn + 1) % self.guards.len();
            let j = self.turn;
            // Whoever saw them last most likely still does.
            let last = self.sights[j].by.filter(|i| ours.contains(i));
            let by = last.filter(|&i| self.covers(i, j, scene, &mut rays)).or_else(|| {
                ours.iter().copied().find(|&i| Some(i) != last && self.covers(i, j, scene, &mut rays))
            });
            self.sights[j].by = by.filter(|_| self.carry != Some(j));
            if by.is_some() {
                rays += 1;
                let chest = self.guards[j].b.p + Y * if self.guards[j].up() { 1.2 } else { 0.25 };
                self.sights[j].hidden = !visible(scene, self.camera(), chest);
                if j == 0 {
                    self.located = true;
                }
            } else if self.sights[j].left > 0. {
                // The player goes on walking while a ghost fades.
                rays += 1;
                self.sights[j].hidden = !visible(scene, self.camera(), self.sights[j].p + Y);
            }
        }
        // Whoever lies on the player's shoulder leaves no ghost where they lay.
        if let Some(s) = self.carry.and_then(|j| self.sights.get_mut(j)) {
            (s.by, s.left) = (None, 0.);
        }
        for (s, g) in self.sights.iter_mut().zip(&self.guards) {
            // Taken back, smashed or without power: the picture is gone at once.
            s.by = s.by.filter(|i| ours.contains(i));
            if s.by.is_some() {
                if s.left <= 0. {
                    s.shown = 0.;
                }
                s.left = LINGER;
                s.p = g.b.p;
                s.face = g.face;
                s.motion = g.motion;
                s.mood = Mood::of(g);
                let pace = if g.up() { (g.b.v.flat().len() / 4.).min(1.) } else { 0. };
                s.haste += (pace - s.haste) * (dt * 5.).min(1.);
            } else {
                s.left = (s.left - dt).max(0.);
            }
            s.shown = (s.shown + dt * 3.).min(1.);
            s.behind += (s.hidden as u8 as f32 - s.behind) * (dt * 7.).min(1.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{arena, run};

    /// The sentry stands in the middle, a camera 8 m south of him, the player far off.
    fn watched() -> Game {
        let mut g = arena();
        g.b.p = V(-30., 0., 30.);
        g.generator = true;
        g.cams.push(Cam {
            p: V(0., 3., 8.),
            face: Z * -1.,
            off: 22.,
            mine: 22.,
            see: 0.,
            circuit: Circuit::Street,
            dead: false,
        });
        g
    }
    #[test]
    fn a_hijacked_camera_shows_who_is_in_front_of_it() {
        let mut g = watched();
        run(&mut g, 0.5);
        assert!(g.sights[1].by == Some(0) && g.sights[1].glow() > 0.9 && g.remote.is_none());
        assert!(g.sights[0].by.is_none() && !g.located, "Voss is out of reach");
        assert_eq!((g.eyes().0, g.eyes().1), (1, 1));
        // The same camera while it still works for the tower.
        g = watched();
        g.cams[0].mine = 0.;
        run(&mut g, 0.5);
        assert!(g.sights[1].by.is_none() && g.eyes().0 == 0);
    }
    #[test]
    fn a_wall_in_front_of_the_camera_hides_people() {
        let mut g = watched();
        g.w.push(Block::new(V(0., 3., 4.), V(10., 3., 0.2)));
        run(&mut g, 0.5);
        assert!(g.sights[1].by.is_none() && g.sights[1].left == 0.);
    }
    #[test]
    fn a_ghost_stays_for_three_seconds() {
        let mut g = watched();
        run(&mut g, 0.5);
        let was = g.sights[1].p;
        g.guards[1].b.p = V(0., 0., -35.);
        run(&mut g, 0.5);
        let s = &g.sights[1];
        assert!(s.by.is_none() && s.glow() > 0.5 && (s.p - was).len() < 0.5);
        run(&mut g, LINGER);
        assert!(g.sights[1].glow() == 0.);
    }
    #[test]
    fn a_body_on_the_shoulder_leaves_no_ghost() {
        let mut g = watched();
        g.guards[1].sleep = true;
        run(&mut g, 0.5);
        g.carry = Some(1);
        run(&mut g, 0.05);
        assert!(g.sights[1].glow() == 0.);
    }
    #[test]
    fn no_hop_to_a_camera_without_power() {
        let mut g = watched();
        let other = Cam { p: V(0., 3., -8.), mine: 0., off: 0., ..g.cams[0].clone() };
        g.cams.push(other);
        g.remote = Some(0);
        (g.yaw, g.pitch, g.energy) = (0., 0., 100.);
        g.cams[1].dead = true;
        g.hop();
        assert!(g.remote == Some(0) && g.energy == 100.);
        g.cams[1].dead = false;
        g.hop();
        assert!(g.remote == Some(1) && g.cam_ours(1) && g.energy < 100.);
    }
    #[test]
    fn hijack_look_through_and_leave() {
        let mut g = watched();
        (g.cams[0].mine, g.cams[0].off) = (0., 0.);
        g.b.p = V(0., 0., 14.);
        let d = (g.cams[0].p - g.eye()).unit();
        (g.yaw, g.pitch, g.energy) = (d.0.atan2(-d.2), d.1.asin(), 100.);
        g.key(32);
        run(&mut g, 0.6);
        assert!(g.cam_ours(0) && g.remote.is_none() && g.sights[1].by == Some(0), "once: it watches");
        let (left, yaw) = (g.energy, g.yaw);
        g.key(32);
        run(&mut g, 0.1);
        assert!(g.remote == Some(0) && g.energy >= left, "twice: its picture, for free");
        g.key(8);
        run(&mut g, 0.1);
        assert!(g.remote.is_none() && g.cam_ours(0), "it goes on watching");
        assert_eq!(g.yaw, yaw, "eyes back where they were");
    }
    #[test]
    fn it_ends_with_the_hijack() {
        let mut g = watched();
        g.cams[0].mine = 1.;
        run(&mut g, 0.8);
        assert!(g.sights[1].by == Some(0));
        run(&mut g, 0.4);
        assert!(g.sights[1].by.is_none() && g.eyes().0 == 0);
        // So it does when somebody shoots the camera.
        g = watched();
        run(&mut g, 0.5);
        g.cams[0].dead = true;
        run(&mut g, 0.1);
        assert!(g.sights[1].by.is_none());
    }
    #[test]
    fn bodies_and_voss_are_seen_too() {
        let mut g = watched();
        g.guards[1].sleep = true;
        g.guards[0].b.p = V(3., 0., 0.);
        run(&mut g, 0.5);
        assert!(g.sights[1].mood == Mood::Out && g.sights[1].light() < 0.7);
        assert!(g.located && g.sights[0].mood == Mood::Target);
    }
    #[test]
    fn the_feed_ends_with_the_hijack() {
        let mut g = watched();
        g.cams[0].mine = 0.5;
        g.remote = Some(0);
        run(&mut g, 0.3);
        assert!(g.remote.is_some());
        run(&mut g, 0.4);
        assert!(g.remote.is_none());
    }
}

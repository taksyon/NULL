//! What makes guards more than walking eyes: they look up while they search, they cover each
//! other's backs, and they wonder about things that were not broken an hour ago.
//!
//! All of it can be seen and heard before it matters, and all of it can be used against them.
//!
//! - **Looking up.** Beams, ledges and balconies used to be safe from everybody. A guard who
//!   searches now stops here and there and lets his flashlight wander along one of them. Only
//!   what the light touches is noticed, and not at once: whoever sees it coming has a second to
//!   slip away, or sits still two metres further on.
//! - **Two of them.** When two search the same corner one walks while the other stands still and
//!   watches his back. Then they change. Together they are hard to surprise, but only one of
//!   them moves at a time, one always hears where they are, and they look into fewer places.
//! - **What has changed.** A pane, a grille or a lamp that is broken makes whoever passes by come
//!   closer and look. Once: a thing that somebody has looked at is known from then on. So a
//!   lamp shot out in the right corner is a good reason for a guard to stand there.
use super::*;

/// How strongly somebody is noticed in the light that goes over the rafters, per second: 1 means
/// that it takes a whole second. The same light on the floor needs a quarter of that.
pub const DAZZLED: f32 = 0.9;
/// The part of the beam that counts, as the cosine of its angle. Ten degrees to each side.
const SPOTLIGHT: f32 = 0.985;
/// How long somebody looks up, in seconds, and how often: at this share of all places. After
/// a Glitch, when the player might be anywhere, it is always.
pub const COMB: f32 = 3.2;
const OFTEN: f32 = 0.4;
/// The flashlight needs a moment to get up there. Until then nobody sees anything.
const RAISE: f32 = 0.5;
/// How far to each side it wanders along the edge, in metres.
const SWEEP: f32 = 1.6;
/// What counts as up there: metres above the feet, and metres away on the floor.
const ABOVE: (f32, f32) = (2.3, 6.5);
const AWAY: (f32, f32) = (1.8, 8.);

/// Two who search within so many metres of each other work together.
const PAIR: f32 = 11.;
/// The longest time one of them stands still for the other, in seconds. After that he goes his
/// way, or a colleague who is stuck would hold up both.
const COVER: f32 = 2.6;
/// So many metres apart are the places they choose.
pub const APART: f32 = 4.;

/// From how far away a broken thing catches the eye, in metres. A lamp is just a dark corner
/// among others and takes a closer look.
const NOTICED: f32 = 11.;
const DARKENED: f32 = 6.;
/// One look explains everything that is broken within so many metres.
const EXPLAINS: f32 = 6.;
/// Whoever breaks more than this is not hiding, and the oldest is forgotten.
const MANY: usize = 40;

data! {
    enum What { Pane, Grille, Lamp }
}
data! {
    /// Something that looks different from yesterday.
    #[derive(Copy, Debug)]
    struct Change {
        p: V,
        what: What,
    }
}

impl Game {
    // --- looking up ---------------------------------------------------------

    /// Something up there where somebody could sit, for a guard who has just arrived at a place
    /// to look around. Most of the time he does not think of it.
    pub fn rafters(&self, i: usize) -> Option<Block> {
        let g = &self.guards[i];
        let luck = |n: u32| chance((g.checked as u32 * 71 + i as u32 * 13 + n) ^ (g.known.0 * 7. + g.known.2 * 3.) as i32 as u32);
        // Everybody who searches looks up once, and says so (`Bark::Search`).
        if g.machine() || !(g.blinked || g.checked == 1 || luck(0) < OFTEN) {
            return None;
        }
        let (feet, head) = (g.b.p, g.head());
        let mut all: Vec<&Block> = (self.w.iter())
            .filter(|b| (ABOVE.0..ABOVE.1).contains(&(b.top() - feet.1)) && !matches!(b.kind, Kind::Body | Kind::Glass | Kind::City))
            .filter(|b| (AWAY.0..AWAY.1).contains(&(brink(b, head) - head).flat().len()))
            .collect();
        // Any of them, but always the same one in the same game.
        let order = |b: &Block| luck((b.p.0 * 13. + b.p.2 * 57. + b.p.1 * 5.) as i32 as u32);
        all.sort_by(|a, b| order(b).total_cmp(&order(a)));
        // A top that somebody could sit on is one that can be seen over: no wall on it.
        all.into_iter().take(24).find(|b| {
            let p = brink(b, head) + Y * 0.35;
            let seat = Block { p: p + Y * 0.3, h: V(0.2, 0.25, 0.2), kind: Kind::Body };
            visible(&self.w, head, p) && !self.w.iter().any(|o| o.kind != Kind::Body && o.overlaps(seat))
        }).copied()
    }

    /// Let the flashlight go along the edge up there. False if there is nothing to look at.
    pub fn comb(&mut self, i: usize, dt: f32) -> bool {
        let g = &mut self.guards[i];
        let Some(b) = g.aloft else { return false };
        let p = brink(&b, g.head());
        // Along the longer side, there and back.
        let side = if b.h.0 > b.h.2 { X } else { Z };
        let long = b.h.0.max(b.h.2);
        let off = SWEEP * (g.wait * std::f32::consts::TAU / COMB).sin();
        let mid = if side == X { b.p.0 } else { b.p.2 };
        let at = if side == X { p.0 } else { p.2 };
        let to = (at + off).clamp(mid - long, mid + long) - at;
        g.focus = p + side * to + Y * 0.35;
        // torch.rs points the light at whatever has the attention.
        g.attention = 0.2;
        g.motion.set(Act::Alert);
        let way = g.focus - g.b.p;
        self.halt(i, dt);
        self.turn(i, way, dt, 3.5);
        true
    }

    /// Is somebody in this direction from the eyes of a guard in the light that he sends over the
    /// rafters?
    pub fn combing(&self, i: usize, to: V) -> bool {
        let g = &self.guards[i];
        let (sin, cos) = g.tilt.sin_cos();
        g.aloft.is_some() && g.wait > RAISE && (g.face * cos + Y * sin).dot(to.unit()) > SPOTLIGHT
    }

    // --- two of them --------------------------------------------------------

    /// Who searches the same corner, if anybody does.
    pub fn partnered(&self, i: usize) -> Option<usize> {
        let g = &self.guards[i];
        let near = |j: &usize| {
            let o = &self.guards[*j];
            *j != i && o.up() && !o.machine() && o.hostile() && o.mind == Mind::Search && o.stun <= 0. && o.turned <= 0.
                && (o.b.p - g.b.p).len() < PAIR && (o.b.p.1 - g.b.p.1).abs() < 1.5
        };
        // Those with a nose or no words work alone.
        let alone = g.machine() || matches!(g.role, Role::Hunter | Role::Protector);
        (0..self.guards.len()).filter(near).filter(|_| !alone).min_by(|a, b| {
            let far = |j: usize| (self.guards[j].b.p - g.b.p).len();
            far(*a).total_cmp(&far(*b))
        })
    }

    /// Before the next place: as long as a colleague is on his way, stand still and look where
    /// he does not. False if it is time to go.
    pub fn cover(&mut self, i: usize, dt: f32) -> bool {
        // If the next room is behind a door, that is the place to stand (teamwork.rs).
        let g = &self.guards[i];
        if g.duty.part == teamwork::Part::Watch || g.wait <= 0. && g.path.is_empty() && g.cover <= 0. {
            match self.partnered(i) {
                Some(j) if self.doorway(i, j, dt) => return true,
                None => self.guards[i].duty = teamwork::Duty::default(),
                _ => {}
            }
        }
        let g = &self.guards[i];
        if g.wait > 0. || !g.path.is_empty() || g.cover > COVER {
            return false;
        }
        let busy = |j: &usize| !self.guards[*j].path.is_empty() || self.guards[*j].duty.part == teamwork::Part::Wake;
        let Some(j) = self.partnered(i).filter(busy) else {
            // He has arrived, or there is nobody. Not for the same leg again.
            if g.cover > 0. {
                self.guards[i].cover = COVER + 1.;
            }
            return false;
        };
        if g.cover <= 0. && g.checked % 2 == 1 {
            self.speak(j, Bark::Investigate);
        }
        let back = self.guards[j].face * -1.;
        let g = &mut self.guards[i];
        g.cover += dt;
        let sway = (g.cover * 2.2).sin() * 0.6;
        let to = V(back.0 + back.2 * sway, 0., back.2 - back.0 * sway);
        g.motion.set(Act::Alert);
        self.halt(i, dt);
        self.turn(i, to, dt, 3.);
        true
    }

    // --- what has changed ---------------------------------------------------

    /// Something is broken from now on.
    pub fn changed(&mut self, p: V, what: What) {
        if self.changes.len() >= MANY {
            self.changes.remove(0);
        }
        self.changes.push(Change { p, what });
    }

    /// A guard on his round comes past something that is not as it was.
    pub fn wonder(&mut self, i: usize, scene: &[Block]) {
        let g = &self.guards[i];
        if self.changes.is_empty() || g.mind != Mind::Routine || !g.hostile() || g.machine() || g.seated > 0. || g.role == Role::Protector {
            return;
        }
        let head = g.head();
        let odd = self.changes.iter().find(|c| {
            let to = c.p - head;
            to.len() < if c.what == What::Lamp { DARKENED } else { NOTICED }
                && g.face.dot(to.flat().unit()) > 0.4
                && visible(scene, head, c.p - to.unit() * 0.4)
        });
        if let Some(p) = odd.map(|c| c.p) {
            self.changes.retain(|c| (c.p - p).len() > EXPLAINS);
            self.think(i, Mind::Suspicious);
            self.speak(i, Bark::Curious);
            let g = &mut self.guards[i];
            (g.focus, g.attention) = (p, 3.);
        }
    }
    /// Whoever came to look, because of the noise for example, knows about it now.
    pub fn understand(&mut self, i: usize) {
        let g = &mut self.guards[i];
        let here = g.b.p;
        // It came from above: then that is where the light goes.
        if g.focus.1 > here.1 + 2.2 && (g.focus - here).flat().len() < 3. {
            g.attention = 0.2;
        }
        self.changes.retain(|c| (c.p - here).len() > EXPLAINS);
    }

    /// The place on the floor from where one looks at something high up, and never the storey
    /// above it. The thing itself, if there is no such place.
    pub fn underneath(&self, at: V) -> V {
        let nav = &level().nav;
        let floor = (0..6).find_map(|k| nav.nearest(at - Y * k as f32).map(|n| nav.nodes[n]).filter(|n| n.1 < at.1 + 0.25 && (*n - at).flat().len() < 2.5));
        floor.map_or(at, |n| V(at.0, n.1, at.2))
    }
}

/// The place at the edge of a beam, a ledge or a balcony that is closest to somebody below.
fn brink(b: &Block, from: V) -> V {
    V(from.0.clamp(b.p.0 - b.h.0, b.p.0 + b.h.0), b.top(), from.2.clamp(b.p.2 - b.h.2, b.p.2 + b.h.2))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1. / 120.;
    const W: usize = 26;
    const SHIFT: usize = 225;
    const CROUCH: usize = 224;

    /// Two guards in the lobby, everybody else asleep and far away. The player is in the street.
    fn night() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.toggle_unseen();
        g.cams.clear();
        g.b = body(START + Y * 0.02);
        for b in &mut g.guards {
            (b.b.p, b.sleep, b.found, b.missed) = (V(0., -60., 0.), true, true, true);
        }
        let two: Vec<usize> = (0..g.guards.len()).filter(|&i| g.guards[i].role == Role::Guard).take(2).collect();
        g.guards.swap(1, two[0]);
        g.guards.swap(2, two[1]);
        // Both with a post and no round.
        let post = level().cast.iter().position(|s| s.role == Role::Guard && s.route.len() == 1).unwrap();
        for (i, x) in [(1, -4.), (2, 1.)] {
            let b = &mut g.guards[i];
            (b.b, b.sleep, b.home, b.wait, b.spawn, b.path) = (body(V(x, 0.32, -42.)), false, V(x, 0.3, -42.), 99., post, Vec::new());
        }
        g
    }
    fn pass(g: &mut Game, seconds: f32) {
        for _ in 0..(seconds * 120.) as usize {
            g.tick(DT, &[0; 512]);
            g.sounds.clear();
        }
    }
    fn hunt(g: &mut Game, who: &[usize], at: V) {
        for &i in who {
            g.guards[i].known = at;
            g.think(i, Mind::Search);
            (g.guards[i].checked, g.guards[i].lost) = (1, 60.);
        }
    }

    #[test]
    fn whoever_searches_the_lobby_shines_a_light_along_something_high_up() {
        let mut g = night();
        g.guards[2].sleep = true;
        hunt(&mut g, &[1], V(-4., 0.3, -42.));
        let mut up = 0.;
        for _ in 0..30 * 120 {
            g.tick(DT, &[0; 512]);
            if g.guards[1].aloft.is_some() && g.guards[1].tilt > 0.25 && g.guards[1].torch > 0.9 {
                up += DT;
            }
        }
        assert!(up > 1.5, "only {up} seconds");
        assert!(g.guards[1].aloft.is_none() || g.guards[1].mind == Mind::Search);
    }

    #[test]
    fn on_a_beam_only_the_light_finds_you_and_it_takes_a_second() {
        let mut g = crate::tests::arena();
        let beam = Block { p: V(0., 4.2, 3.), h: V(3., 0.1, 0.15), kind: Kind::Beam };
        g.w.push(beam);
        g.b = body(V(0., 4.32, 3.));
        let guard = &mut g.guards[1];
        (guard.mind, guard.face, guard.torch) = (Mind::Search, Z, 1.);
        let to = (g.eye() - g.guards[1].head()).unit();
        g.guards[1].tilt = to.1.asin();
        let scene = g.scene();
        assert!(to.1 > 0.62, "not steep enough to mean anything");
        assert_eq!(g.notice(1, &scene), 0., "nobody looks up there without a reason");
        (g.guards[1].aloft, g.guards[1].wait) = (Some(beam), 0.1);
        assert_eq!(g.notice(1, &scene), 0., "the light is still on its way");
        g.guards[1].wait = 1.;
        assert_eq!(g.notice(1, &scene), DAZZLED);
        // Two metres further along the beam it passes by.
        g.b.p.0 += 2.;
        assert_eq!(g.notice(1, &scene), 0.);
    }

    #[test]
    fn of_two_who_search_together_one_watches_the_back_of_the_other() {
        let mut g = night();
        hunt(&mut g, &[1, 2], V(-2., 0.3, -42.));
        let (mut both, mut one, mut covered, mut calm) = (0, 0, 0, 99.);
        for step in 0..60 * 120 {
            g.tick(DT, &[0; 512]);
            let walks = |i: usize| g.guards[i].mind == Mind::Search && g.guards[i].b.v.flat().len() > 0.8;
            match walks(1) as u8 + walks(2) as u8 {
                2 => both += 1,
                1 => one += 1,
                _ => {}
            }
            covered += (1..3).any(|i| g.guards[i].cover > 0. && g.guards[i].cover < COVER) as i32;
            if (1..3).all(|i| g.guards[i].mind == Mind::Routine) {
                calm = step as f32 * DT;
                break;
            }
        }
        assert!(covered > 240 && one > 2 * both, "together {both}, one {one}, covering {covered}");
        assert!(calm < 60., "a search has to end");
    }

    #[test]
    fn a_broken_pane_is_looked_at_once() {
        let mut g = night();
        g.guards[2].sleep = true;
        g.guards[1].face = Z;
        g.changed(V(-4., 1.5, -36.), What::Pane);
        pass(&mut g, 1.);
        assert_eq!(g.guards[1].mind, Mind::Suspicious);
        pass(&mut g, 2.);
        assert_eq!(g.guards[1].mind, Mind::Investigate);
        pass(&mut g, 4.);
        assert!((g.guards[1].b.p - V(-4., 0.3, -36.)).flat().len() < 2., "he did not go there: {:?}", g.guards[1].b.p);
        pass(&mut g, 14.);
        assert!(g.guards[1].mind == Mind::Routine && g.changes.is_empty(), "{:?}", g.guards[1].mind);
        assert_eq!((g.heat, g.alarm), (0, 0.), "a broken pane is no alarm");
    }
    #[test]
    fn a_lamp_that_is_out_is_only_noticed_from_close_by() {
        let mut g = night();
        g.guards[2].sleep = true;
        g.guards[1].face = Z;
        g.changed(V(-4., 2.6, -34.), What::Lamp);
        pass(&mut g, 2.);
        assert_eq!((g.guards[1].mind, g.changes.len()), (Mind::Routine, 1));
        g.guards[1].b.p.2 = -38.5;
        g.guards[1].home.2 = -38.5;
        pass(&mut g, 1.);
        assert_eq!((g.guards[1].mind, g.changes.len()), (Mind::Suspicious, 0));
    }

    /// What a claw does that slips off a beam: a noise high up beside him.
    #[test]
    fn a_noise_on_a_beam_brings_a_guard_below_it_with_his_light_up() {
        let mut g = night();
        g.guards[2].sleep = true;
        let at = V(-4., 3.6, -38.);
        g.noise.push((at, 7.));
        g.guards[1].face = Z;
        pass(&mut g, 1.);
        assert!(g.guards[1].tilt > 0.3 && g.guards[1].torch > 0.9, "he looks at the floor");
        pass(&mut g, 4.);
        let b = &g.guards[1];
        assert!((b.b.p - at).flat().len() < 1.5, "he stays where he is: {:?} {:?} known {:?}", b.b.p, b.mind, b.known);
    }

    #[test]
    fn an_alarm_works_out_one_way_at_a_time_and_nobody_waits_for_long() {
        let mut g = Game::new();
        g.menu = false;
        g.teleport(14);
        let p = g.b.p;
        let all: Vec<usize> = (1..g.guards.len()).filter(|&k| g.guards[k].hostile() && g.guards[k].up() && !g.guards[k].machine() && level().nav.connected(g.guards[k].b.p, p) && (g.guards[k].b.p - p).len() > 3.).collect();
        assert!(all.len() > 12);
        for &k in &all {
            g.guards[k].known = p;
            g.think(k, Mind::Combat);
        }
        let mut left = all.clone();
        for step in 0..120 {
            let before = left.len();
            g.tick(DT, &[0; 512]);
            left.retain(|&k| g.guards[k].path.is_empty());
            assert!(before - left.len() <= 2, "{} ways in step {step}", before - left.len());
        }
        assert!(left.len() < all.len() / 4, "{} of {} still wait", left.len(), all.len());
    }

    /// Send one guard from place to place around `mid`. Where does he stay behind?
    fn stuck_around(mid: V, wide: f32) -> Vec<(V, V, V)> {
        let nav = &level().nav;
        let near: Vec<V> = nav.nodes.iter().copied().filter(|p| (*p - mid).len() < wide && (p.1 - mid.1).abs() < 2. && nav.connected(*p, mid)).collect();
        let mut bad = Vec::new();
        let mut g = night();
        g.guards.truncate(2);
        for (n, from) in near.iter().enumerate() {
            for to in [mid, near[(n * 7 + 3) % near.len()], near[(n * 13 + 5) % near.len()]] {
                for (a, b) in [(*from, to), (to, *from)] {
                    // On a stair the body has to stand a step higher than the middle of its place.
                    let free = |p: &V| !g.w.iter().any(|b| b.overlaps(Block { p: *p + Y * (HUMAN.1 + 0.01), h: HUMAN, kind: Kind::Body }));
                    let Some(a) = (0..8).map(|k| a + Y * (0.02 + k as f32 * 0.1)).find(free) else { continue };
                    g.guards[1].b = body(a);
                    (g.guards[1].path, g.guards[1].repath, g.guards[1].stuck) = (Vec::new(), 0., 0.);
                    let there = (0..40 * 120).any(|_| {
                        g.beat += 1;
                        g.ways = 1;
                        g.guards[1].repath -= DT;
                        let scene = near_solids(&g.w, g.guards[1].b.p);
                        let done = g.go(1, b, 2.4, DT);
                        g.move_body(1, DT, &scene);
                        done
                    });
                    if !there || (g.guards[1].b.p - b).flat().len() > 1.6 {
                        bad.push((a, b, g.guards[1].b.p));
                    }
                }
            }
        }
        bad
    }
    fn near_solids(w: &[Block], p: V) -> Vec<Block> {
        crate::physics::near(w, p, HUMAN, 2.)
    }
    #[test]
    fn nobody_gets_stuck_in_the_capsule_hotel() {
        let bad = stuck_around(V(19., 4.25, -16.), 6.5);
        assert!(bad.is_empty(), "{} ways end early: {bad:.1?}", bad.len());
    }

    /// What became of one walk.
    #[derive(Default)]
    struct Walk {
        /// Seconds until the first guard was sure, how often that happened, and how long they
        /// fought and searched in all.
        first: Option<f32>,
        spotted: i32,
        fights: f32,
        hunts: f32,
        lost: f32,
        errands: i32,
    }

    /// Somebody who cannot die walks from one place of the building to the next, some crouched, some in a
    /// hurry, and every other one breaks a pane, a grille or a lamp on the way.
    fn stroll(seed: u32, seconds: f32) -> Walk {
        let nav = &level().nav;
        let luck = |n: u32| chance(seed.wrapping_mul(7919).wrapping_add(n.wrapping_mul(104_729)));
        let mut g = Game::new();
        g.menu = false;
        let home = |p: &V| (-20. ..20.).contains(&p.0) && (-71. ..-34.).contains(&p.2) && (0. ..27.).contains(&p.1);
        let places: Vec<V> = nav.nodes.iter().copied().filter(|p| home(p) && nav.connected(*p, V(0., 0.3, -42.))).collect();
        let some = |n: u32| places[(luck(n) * places.len() as f32) as usize % places.len()];
        // Not in front of somebody's nose.
        let start = (0..60).map(|n| some(1000 + n)).find(|p| g.guards.iter().all(|b| !b.up() || (b.b.p - *p).len() > 12.)).unwrap_or(places[0]);
        g.b = body(start + Y * 0.02);
        let (mut way, mut trips, mut still) = (Vec::<V>::new(), 0u32, 0f32);
        let mut out = Walk::default();
        let style = seed % 3;
        for step in 0..(seconds * 120.) as u32 {
            let here = g.b.p;
            if still > 1.5 || way.is_empty() {
                still = 0.;
                trips += 1;
                out.errands += 1;
                let goal = (0..40).map(|n| some(trips * 97 + n)).find(|p| (8. ..30.).contains(&(*p - here).len())).unwrap_or(places[1]);
                way = nav.path(here, goal).unwrap_or_default();
                way.reverse();
            }
            while way.last().is_some_and(|p| (*p - here).flat().len() < 0.35) {
                way.pop();
            }
            let mut held = [0u8; 512];
            if let Some(p) = way.last() {
                let d = *p - here;
                (g.yaw, g.pitch) = (d.0.atan2(-d.2), 0.);
                held[W] = 1;
                held[SHIFT] = (style == 2) as u8;
                held[CROUCH] = (style == 1) as u8;
            }
            if seed % 2 == 1 && step % 1800 == 900 {
                let near = |b: &Block| matches!(b.kind, Kind::Glass | Kind::Vent) && (b.p - here).len() < 9.;
                if let Some(k) = g.w.iter().position(near) {
                    let at = g.w[k].p;
                    g.shatter(k, shards::Blow::new(at, Z, 0.3));
                }
                let lamp = level().lamps.iter().position(|l| (l.p - here).len() < 7. && l.flicker >= 0.);
                if let Some(k) = lamp {
                    g.dark[k] = true;
                }
            }
            g.hp = 100.;
            g.tick(DT, &held);
            out.lost += 100. - g.hp;
            g.sounds.clear();
            g.reading = None;
            still = if (g.b.p - here).flat().len() < 0.003 { still + DT } else { 0. };
            if g.tally.spotted > 0 && out.first.is_none() {
                out.first = Some(step as f32 * DT);
            }
            let any = |m: Mind| g.guards.iter().any(|b| b.up() && b.mind == m) as u8 as f32 * DT;
            out.fights += any(Mind::Combat);
            out.hunts += any(Mind::Search);
        }
        out.spotted = g.tally.spotted;
        out
    }

    /// How dangerous the building is for somebody who walks through it without a thought. For
    /// before and after: `GAMES=300 LONG=90 dev/test -v who_gets_caught`.
    #[test]
    #[ignore = "a measurement"]
    fn who_gets_caught() {
        let number = |name: &str, usual: usize| std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(usual);
        let (games, long) = (number("GAMES", 300), number("LONG", 90) as f32);
        let next = std::sync::atomic::AtomicUsize::new(0);
        let done = std::sync::Mutex::new(Vec::new());
        std::thread::scope(|s| {
            for _ in 0..12 {
                s.spawn(|| loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= games {
                        break;
                    }
                    let walk = stroll(i as u32, long);
                    done.lock().unwrap().push((i, walk));
                });
            }
        });
        let all = done.into_inner().unwrap();
        for (name, pick) in [("walking", 0), ("crouched", 1), ("running", 2)] {
            let some: Vec<&Walk> = all.iter().filter(|(i, _)| i % 3 == pick).map(|(_, w)| w).collect();
            let n = some.len().max(1) as f32;
            let mean = |f: &dyn Fn(&Walk) -> f32| some.iter().map(|w| f(w)).sum::<f32>() / n;
            println!(
                "{name:9} recognised {:3.0} %, by {:.1} guards, first after {:4.1} s; fights {:4.1} s, hunts {:4.1} s, lost {:3.0} hp, {:.1} errands",
                mean(&|w| w.first.is_some() as u8 as f32) * 100.,
                mean(&|w| w.spotted as f32),
                some.iter().filter_map(|w| w.first).sum::<f32>() / some.iter().filter(|w| w.first.is_some()).count().max(1) as f32,
                mean(&|w| w.fights), mean(&|w| w.hunts), mean(&|w| w.lost), mean(&|w| w.errands as f32),
            );
        }
    }
}

//! Sprinklers, wet floors and the fire alarm.
//!
//! The rooms of the tower have sprinklers in their ceilings. Heat opens them: over
//! the fire first, together with the ones next to it. They need no electricity.
//! Under them fires go out, footsteps drown, and the floor stays wet for a good
//! minute. Water conducts: an electric round, or an electromagnetic pulse, into a
//! wet room reaches everybody who stands in it.
//!
//! Water on a sensor rings the fire bell, and so does the red box on the wall. The
//! building then does what the law demands of it: staff doors of that storey unlock,
//! and people without a weapon leave their desks until it is over. Director Voss is
//! no exception. His people take him to the safe room.
use super::*;
use crate::clutter::Piece;

/// One nozzle in a ceiling.
pub struct Head {
    /// Just below the ceiling.
    pub p: V,
    /// The floor under it.
    pub floor: f32,
}
data! {
    /// What the water is doing at one of them.
    #[derive(Copy, Default, Debug, PartialEq)]
    struct Nozzle {
        /// How hot it is, 0..1, and how long it still runs.
        heat: f32,
        left: f32,
        /// How wet the floor is, 0..1, and the seconds it stays electrified.
        soak: f32,
        live: f32,
    }
}
/// Which rooms have them.
const ROOMS: [&str; 8] = ["GENERATOR HALL", "SERVICE LOBBY", "LOBBY", "OFFICES", "NEURAL LABS", "ARCHIVE", "EXECUTIVE GARDENS", "PENTHOUSE"];
/// Distance between two of them, and how far one reaches on the floor.
pub const GRID: f32 = 3.6;
pub const REACH: f32 = 2.3;
/// Seconds one runs, and until the floor has dried.
pub const RUN: f32 = 20.;
const DRY: f32 = 80.;
/// Seconds of flames below until one opens.
const FUSE: f32 = 3.;
/// Seconds the bell rings.
pub const RING: f32 = 26.;

/// All of them, found by looking up from the floor plan.
pub fn heads() -> &'static [Head] {
    static ALL: std::sync::OnceLock<Vec<Head>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let l = level();
        let mut out: Vec<Head> = Vec::new();
        for z in l.zones.iter().filter(|z| ROOMS.contains(&z.name)) {
            // The floor plan of the tower is the same all the way up, so is the grid.
            let (cols, rows) = (((z.max.0 - z.min.0) / GRID) as i32, ((z.max.2 - z.min.2) / GRID) as i32);
            for i in 0..=cols {
                for j in 0..=rows {
                    let from = V(z.min.0 + 1.3 + i as f32 * GRID, z.min.1 + 1.95, z.min.2 + 1.5 + j as f32 * GRID);
                    let inside = Block { p: from, h: V(0.28, 0.1, 0.28), kind: Kind::Body };
                    if !z.holds(from) || l.built().iter().any(|b| b.overlaps(inside)) {
                        continue;
                    }
                    let up = l.built().iter().map(|b| (b.ray(from, Y), b)).min_by(|a, b| a.0.total_cmp(&b.0));
                    let Some((t, b)) = up else { continue };
                    let down = below(&l.w, from, 9.);
                    if !(0.4..3.3).contains(&t) || down > 2.9 || !matches!(b.kind, Kind::Concrete | Kind::Panel | Kind::Tile | Kind::Steel | Kind::Carpet | Kind::Wood | Kind::Marble) {
                        continue;
                    }
                    // Below tiles and slats they hang at the end of a longer pipe.
                    let lid = wall(&l.w[l.soffits..], from, Y);
                    let p = from + Y * t.min(lid);
                    // Lamps were there first, and the ceiling has to be wide enough.
                    let lamp = l.lamps.iter().chain(&l.dead).any(|q| (q.p - p).flat().len() < 0.75 && (q.p.1 - p.1).abs() < 1.);
                    let edge = (p.0 - b.p.0).abs() > b.h.0 - 0.15 || (p.2 - b.p.2).abs() > b.h.2 - 0.15;
                    if !lamp && !edge {
                        out.push(Head { p, floor: from.1 - down });
                    }
                }
            }
        }
        out
    })
}
/// The red boxes on the walls, by their number among the things.
pub fn buttons() -> &'static [usize] {
    static ALL: std::sync::OnceLock<Vec<usize>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let things = level().things.iter().enumerate();
        things.filter(|(_, t)| t.item == Piece::Firealarm).map(|(i, _)| i).collect()
    })
}

/// Is a point on the patch of floor below this one, or in the air above it?
fn covers(h: &Head, p: V, reach: f32) -> bool {
    (p - h.p).flat().len() < reach && p.1 < h.p.1 && p.1 > h.floor - 0.3
}

impl Game {
    /// Is a sprinkler running above this point?
    pub fn showered(&self, p: V) -> bool {
        self.bell > 0. && heads().iter().zip(&self.nozzles).any(|(h, n)| n.left > 0. && covers(h, p, REACH))
    }
    /// How wet the floor is at a point, 0..1. Only for somebody standing on it.
    pub fn soaked(&self, p: V) -> f32 {
        let near = heads().iter().zip(&self.nozzles).filter(|(h, n)| n.soak > 0. && covers(h, p + Y * 0.05, REACH) && p.1 < h.floor + 0.3);
        near.map(|(_, n)| n.soak).fold(0., f32::max)
    }
    /// A current in the water: everything wet that belongs together is live.
    pub fn electrify(&mut self, p: V, reach: f32) -> bool {
        let wet = |n: &Nozzle| n.soak > 0.15;
        let mut todo: Vec<usize> = (0..heads().len())
            .filter(|&k| wet(&self.nozzles[k]) && covers(&heads()[k], V(p.0, p.1.max(heads()[k].floor + 0.05), p.2), REACH + reach))
            .filter(|&k| (p.1 - heads()[k].floor).abs() < 0.6 + reach)
            .collect();
        let hit = !todo.is_empty();
        while let Some(k) = todo.pop() {
            if self.nozzles[k].live > 0. {
                continue;
            }
            self.nozzles[k].live = 5.;
            let h = &heads()[k];
            self.sounds.push(Cue::Spark(V(h.p.0, h.floor, h.p.2)));
            for (j, o) in heads().iter().enumerate() {
                // Patches that touch carry it on.
                if wet(&self.nozzles[j]) && self.nozzles[j].live <= 0. && (o.floor - h.floor).abs() < 0.1 && (o.p - h.p).flat().len() < REACH * 2. {
                    todo.push(j);
                }
            }
        }
        hit
    }
    /// Open one, together with the ones around it in the same room.
    fn open_up(&mut self, k: usize) {
        let at = &heads()[k];
        for (j, h) in heads().iter().enumerate() {
            let far = (h.p - at.p).len();
            if self.nozzles[j].left <= 0. && far < GRID * 1.5 && (far < 0.1 || visible(&self.w, at.p - Y * 0.15, h.p - Y * 0.15)) {
                self.nozzles[j].left = RUN - far * 0.4;
                self.nozzles[j].heat = 0.;
            }
        }
        let at = V(at.p.0, at.floor + 1.5, at.p.2);
        self.ring(at);
    }
    /// The fire bell.
    pub fn ring(&mut self, at: V) {
        if self.bell <= 0. {
            self.noise.push((at, 15.));
            self.sounds.push(Cue::Switch);
        }
        self.bell = RING;
        self.bell_at = at;
    }
    /// Is this point on the storey where the bell rings?
    pub fn evacuated(&self, p: V) -> bool {
        self.bell > 0. && {
            let here = |q: V| level().zones.iter().position(|z| z.holds(q));
            (p.1 - self.bell_at.1).abs() < 3.6 && here(p + Y * 0.2) == here(self.bell_at)
        }
    }

    /// Water and bell, every tick.
    pub fn sprinkle(&mut self, dt: f32) {
        const PACE: u32 = 12;
        if self.beat.is_multiple_of(PACE) && !self.fires.is_empty() {
            let step = dt * PACE as f32 / FUSE;
            let mut hot = Vec::new();
            for (k, h) in heads().iter().enumerate() {
                if self.nozzles[k].left > 0. {
                    continue;
                }
                let heat = self.fires.iter().any(|f| {
                    f.vigor() > 0.5 && covers(h, f.p + Y * 0.1, 2.6) && visible(&self.w, h.p - Y * 0.1, f.mid() + Y * (f.h.1 + 0.15))
                });
                let n = &mut self.nozzles[k];
                n.heat = (n.heat + if heat { step } else { -step * 0.3 }).max(0.);
                if n.heat >= 1. {
                    hot.push(k);
                }
            }
            for k in hot {
                self.open_up(k);
            }
        }
        let mut shocks = Vec::new();
        for (k, n) in self.nozzles.iter_mut().enumerate() {
            if *n == Nozzle::default() {
                continue;
            }
            if n.left > 0. {
                n.left = (n.left - dt).max(0.);
                n.soak = (n.soak + dt / 1.6).min(1.);
                // The bell does not stop while the water runs.
                self.bell = self.bell.max(1.);
            } else {
                n.soak = (n.soak - dt / DRY).max(0.);
            }
            n.live = (n.live - dt).max(0.);
            if n.live > 0. {
                shocks.push(k);
            }
        }
        for k in shocks {
            let h = &heads()[k];
            let wet = |p: V| (p - h.p).flat().len() < REACH && (p.1 - h.floor).abs() < 0.25;
            if wet(self.b.p) {
                self.wounded(dt * 22., None);
            }
            for g in 0..self.guards.len() {
                if self.guards[g].up() && self.guards[g].role != Role::Drone && wet(self.guards[g].b.p) {
                    self.guards[g].stun = 2.5;
                    self.guards[g].aim = 0.;
                }
            }
            if (self.beat + k as u32).is_multiple_of(5) {
                let (a, r) = (chance(self.beat + k as u32) * std::f32::consts::TAU, chance(self.beat * 3 + k as u32).sqrt() * REACH);
                self.fx.push((V(h.p.0 + a.cos() * r, h.floor + 0.04, h.p.2 + a.sin() * r), Y * 1.3, 0.2, 0x9fe8ff));
            }
        }
        if self.bell <= 0. {
            return;
        }
        self.bell = (self.bell - dt).max(0.);
        // Fail-safe locks: staff doors on this storey stand open.
        for i in 0..self.doors.len() {
            if self.doors[i].lock == Lock::Staff && self.evacuated(self.doors[i].shut.p) {
                self.doors[i].hold = self.doors[i].hold.max(0.4);
            }
        }
        if self.beat.is_multiple_of(40) {
            for i in 0..self.guards.len() {
                if self.evacuated(self.guards[i].b.p + Y) {
                    self.file_out(i);
                }
            }
        }
    }
    /// Leave the room, without hurry and without a scream.
    fn file_out(&mut self, i: usize) {
        let g = &self.guards[i];
        let staff = !g.hostile() || g.boss;
        if !g.up() || !staff || g.mind != Mind::Routine || g.freed || g.stun > 0. || g.role == Role::Subject || self.menace > 0. {
            return;
        }
        let (here, boss) = (g.b.p, g.boss);
        let nav = &level().nav;
        let away = |p: &V| (*p - self.bell_at).len();
        let goal = if boss {
            Some(ai::SAFE_ROOM)
        } else {
            nav.ring(here, 6., 15., 24.).into_iter().max_by(|a, b| away(a).total_cmp(&away(b)))
        };
        let Some(goal) = goal else { return };
        let Some(mut path) = nav.path(here, goal) else { return };
        path.reverse();
        self.think(i, Mind::Flee);
        let g = &mut self.guards[i];
        g.path = path;
        g.goal = goal;
        g.drill = true;
        g.lost = 0.;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;

    fn quiet() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.no_radio();
        g
    }

    /// They hang from a ceiling, over a floor, and there are some on every storey.
    #[test]
    fn every_storey_of_the_tower_has_sprinklers() {
        let l = level();
        for (k, y) in FLOOR.iter().enumerate() {
            let n = heads().iter().filter(|h| (h.floor - y).abs() < 0.2).count();
            assert!(n >= 9, "storey {k} has only {n}");
        }
        for h in heads() {
            assert!(wall(&l.w, h.p - Y * 0.1, Y) < 0.12, "{:?} hangs in the air", h.p);
            assert!((2.2..4.9).contains(&(h.p.1 - h.floor)), "{:?} above {}", h.p, h.floor);
        }
        assert!(heads().len() < 420, "{} sprinklers", heads().len());
    }

    /// Fire, water, a wet floor, and a current through it.
    #[test]
    fn a_fire_opens_them_and_they_put_it_out() {
        let mut g = quiet();
        for who in &mut g.guards {
            who.hp = 0;
        }
        let h = heads().iter().find(|h| h.floor > 4.5 && h.floor < 5.5).unwrap();
        let p = V(h.p.0 + 0.5, h.floor, h.p.2);
        g.b.p = p + X * 60.;
        g.spill(p, 0.6, 60.);
        assert!(!g.electrify(p, 0.), "the floor is still dry");
        let mut wet = 0.;
        for _ in 0..(12. / DT) as usize {
            g.beat += 1;
            g.blaze(DT);
            g.sprinkle(DT);
            wet += if g.showered(p + Y) { DT } else { 0. };
        }
        assert!(g.fires.is_empty(), "{:?}", g.fires);
        assert!(wet > 6. && g.bell > 0., "{wet} seconds of water, bell {}", g.bell);
        assert!(g.soaked(p) > 0.9 && g.soaked(p + Y * 2.) == 0.);
        // Whoever stands in it now has a problem.
        g.guards[3].hp = 3;
        g.guards[3].b.p = p;
        assert!(g.electrify(p, 0.));
        g.sprinkle(DT);
        assert!(g.guards[3].stun > 2.);
        // It dries, and falls silent.
        for _ in 0..((RUN + DRY + RING) / DT) as usize {
            g.beat += 1;
            g.sprinkle(DT);
        }
        assert_eq!(g.soaked(p), 0.);
        assert_eq!(g.bell, 0.);
        assert!(g.nozzles.iter().all(|n| *n == Nozzle::default()));
    }

    /// The bell opens the staff doors of its own storey and sends people out.
    #[test]
    fn the_bell_unlocks_staff_doors_and_clears_the_offices() {
        assert!(buttons().len() >= 6, "{} fire alarms", buttons().len());
        let mut g = quiet();
        g.b.p = V(0., 0., 20.);
        g.cloak = 99.;
        let door = g.doors.iter().position(|d| d.lock == Lock::Staff && (d.shut.p.1 - FLOOR[1]).abs() < 3.);
        let door = door.expect("a staff door in the offices");
        g.ring(V(g.doors[door].shut.p.0, FLOOR[1] + 1.5, g.doors[door].shut.p.2 + 1.5));
        for _ in 0..240 {
            g.tick(DT, &[0; 512]);
        }
        assert!(g.doors[door].open > 0.9, "still shut");
        let below_ = g.doors.iter().filter(|d| d.lock == Lock::Staff && d.shut.p.1 < 3.9 && d.shut.p.1 > 0.);
        assert!(below_.clone().count() == 0 || below_.clone().any(|d| d.open < 0.1), "only one storey");
        let staff = |g: &Game| g.guards.iter().filter(|b| b.civilian() && b.drill).count();
        assert!(staff(&g) > 0, "nobody left their desk");
        assert!(g.tally.found == 0 && g.alarm <= 0., "{} bodies, alarm {}", g.tally.found, g.alarm);
    }
}

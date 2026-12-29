//! Steam: from grates in the street, and from the valves of old pipes.
//!
//! The city below breathes through its grates. Nobody can see through one of those
//! columns, so whoever steps into it, or behind it, is out of sight.
//!
//! A valve holds its breath until somebody hits it, with the blade, a round, or a
//! bottle, or turns it by hand, which leaves a moment to step aside. It then blows a
//! white cloud across the room for a while. Anybody standing in front of it is
//! scalded and staggers, and the hiss covers footsteps. After that the pressure has
//! to build up again.
use super::*;

/// Grates in the ground, always steaming.
pub const GRATES: [V; 9] = [
    // Between the blowers and the underpass, where the light from there falls through it.
    V(2., 0., 4.1),
    V(26.2, 0., 1.0),
    V(25.6, 0., -17.6),
    V(-23.4, 0., -29.2),
    V(-22.4, 0., -51.2),
    V(8.6, 0., -26.8),
    V(54.4, 0., -19.4),
    V(-24.0, 0., 6.4),
    // Below the kitchen of Market Row.
    V(16.9, 0., 11.6),
];
/// Valves: where they are, and which way they blow.
pub const VALVES: [(V, V); 11] = [
    (V(-27.75, -4.8, -32.2), X),
    (V(-17.65, -4.8, -47.6), X),
    (V(-7.6, -4.8, -36.35), V(0., 0., -1.)),
    (V(-37.65, -4.8, -27.8), X),
    (V(-18.4, 1.2, -44.0), V(-1., 0., 0.)),
    (V(18.4, 1.3, -45.3), X),
    (V(-6.25, 1.2, 14.3), X),
    (V(58.98, 1.2, -29.3), V(-1., 0., 0.)),
    (V(-11.7, 16.2, -63.6), X),
    (V(58.98, 11.2, -31.4), V(-1., 0., 0.)),
    // In the pump hall, beside the gate to the street.
    (V(-7.05, 1.2, 8.2), V(-1., 0., 0.)),
];
/// Seconds a valve blows, and seconds until it is ready again.
pub const BLOW: f32 = 13.;
pub const REFILL: f32 = 25.;
/// Turned by hand, it takes this long to give way.
const CREAK: f32 = 1.4;
/// How far the cloud reaches around its middle.
const CLOUD: f32 = 2.2;

/// How long ago a valve started to blow, for a countdown from `Game::steam`. Below
/// zero while it is still creaking.
pub fn age(left: f32) -> f32 {
    BLOW + REFILL - left
}
/// How thick the cloud is, 0..1.
fn strength(left: f32) -> f32 {
    if left <= REFILL {
        return 0.;
    }
    (age(left) / 0.8).clamp(0., 1.) * ((left - REFILL) / 2.5).min(1.)
}

/// Length of the part of a line that is inside a ball.
fn chord(a: V, b: V, mid: V, r: f32) -> f32 {
    let (d, len) = ((b - a).unit(), (b - a).len());
    let to = mid - a;
    let along = to.dot(d);
    let half = r * r - (to.dot(to) - along * along);
    if half <= 0. {
        return 0.;
    }
    let half = half.sqrt();
    ((along + half).min(len) - (along - half).max(0.)).max(0.)
}

impl Game {
    /// Every cloud right now, as balls: middle, radius, and how much of a line of
    /// sight has to be inside to end there.
    fn clouds(&self) -> impl Iterator<Item = (V, f32, f32)> + '_ {
        let columns = GRATES.iter().flat_map(|p| [(*p + Y * 0.9, 0.62, 0.45), (*p + Y * 1.8, 0.72, 0.45)]);
        let jets = VALVES.iter().zip(&self.steam).filter(|(_, left)| **left > REFILL).map(|((p, out), left)| {
            (*p + *out * 1.7 + Y * 0.2, CLOUD * strength(*left), 0.9)
        });
        // Powder from an extinguisher, and the smoke above a good fire (blaze.rs).
        let powder = self.mist.iter().map(|(p, left)| {
            let thick = ((blaze::DUST - left) / 0.7).clamp(0., 1.) * (left / 3.).min(1.);
            (*p + Y * 0.2, blaze::DUST_REACH * thick, 0.8)
        });
        let smoke = self.fires.iter().filter(|f| f.vigor() > 0.6 && f.h.0.max(f.h.2) > 0.4).map(|f| {
            (f.p + Y * (f.h.1 * 2. + 1.1), 0.95, 0.9)
        });
        columns.chain(jets).chain(powder).chain(smoke)
    }
    /// Is there steam between two points, too thick to see through?
    pub fn fogged(&self, a: V, b: V) -> bool {
        self.clouds().any(|(mid, r, most)| r > 0.2 && chord(a, b, mid, r) > most)
    }
    /// Is the player standing in it?
    pub fn shrouded(&self) -> bool {
        let p = self.b.p + Y;
        self.clouds().any(|(mid, r, most)| (mid - p).len() < r - most * 0.6)
    }
    /// How loudly a valve hisses, 0..1.
    pub fn hiss(&self, i: usize) -> f32 {
        strength(self.steam[i])
    }
    /// Can this valve be opened?
    pub fn ready(&self, i: usize) -> bool {
        self.steam[i] <= 0.
    }
    /// Turn the wheel. It gives way a moment later.
    pub fn unscrew(&mut self, i: usize) {
        self.steam[i] = BLOW + REFILL + CREAK;
        self.sounds.push(Cue::Reel);
        self.say("STAND CLEAR");
    }
    /// Something hit the scenery at `p`. If there is a valve, it bursts, and a car
    /// complains.
    pub fn jolt(&mut self, p: V, reach: f32) {
        self.startle(p, reach);
        self.rattle(p, reach);
        for (n, &i) in blaze::extinguishers().iter().enumerate() {
            if !self.spent[n] && (level().things[i].bounds().p - p).len() < reach + 0.1 {
                self.powder_burst(n);
            }
        }
        for i in 0..VALVES.len() {
            if self.ready(i) && (VALVES[i].0 - p).len() < reach {
                self.steam[i] = BLOW + REFILL + 0.02;
            }
        }
    }
    /// How far a noise at `p` carries next to a hissing valve: hardly at all, unless
    /// it is loud.
    pub fn hissing(&self, p: V) -> bool {
        VALVES.iter().zip(&self.steam).any(|((at, _), left)| strength(*left) > 0.3 && (*at - p).len() < 7.)
            // The same goes for a sprinkler.
            || self.bell > 0. && sprinkle::heads().iter().zip(&self.nozzles).any(|(h, n)| n.left > 0. && (h.p - p).len() < 6.)
    }
    /// Let the pressure out, and build it up again.
    pub fn vent(&mut self, dt: f32) {
        for i in 0..VALVES.len() {
            let before = self.steam[i];
            if before <= 0. {
                continue;
            }
            let left = (before - dt).max(0.);
            self.steam[i] = left;
            if age(before) < 0. && age(left) >= 0. {
                self.erupt(i);
            }
        }
    }
    fn erupt(&mut self, i: usize) {
        let (p, out) = VALVES[i];
        self.sounds.push(Cue::Burst(p));
        self.noise.push((p + out * 0.4, 14.));
        let mid = p + out * 1.5;
        // Hot water all over whoever is right in front of it.
        if (self.b.p + Y - mid).len() < 1.3 {
            self.wounded(9., None);
        }
        for k in 0..self.guards.len() {
            let g = &self.guards[k];
            if !g.up() || g.machine() || (g.b.p + Y - mid).len() > 2.3 || !visible(&self.w, p + out * 0.3, g.b.p + Y) {
                continue;
            }
            if !g.hostile() {
                self.panic(k, p);
                continue;
            }
            let g = &mut self.guards[k];
            g.stun = g.stun.max(2.4);
            g.motion.set(Act::Stagger);
            g.focus = p;
            g.attention = 3.;
            self.speak(k, Bark::Pain);
            if self.guards[k].mind != Mind::Combat {
                self.think(k, Mind::Investigate);
                self.guards[k].known = p + out;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;

    fn run(g: &mut Game, seconds: f32) {
        for _ in 0..(seconds / DT) as usize {
            g.tick(DT, &[0; 512]);
        }
    }

    /// Grates lie on open ground, valves on a wall with room in front.
    #[test]
    fn grates_and_valves_are_where_they_make_sense() {
        let l = level();
        let mut wrong = Vec::new();
        for p in GRATES {
            if (below(&l.w, p + Y * 0.3, 1.) - 0.3).abs() > 0.03 {
                wrong.push(format!("no ground under the grate at {p:?}"));
            }
            let column = Block { p: p + Y * 1.3, h: V(0.4, 1.2, 0.4), kind: Kind::Body };
            if l.w.iter().any(|b| b.overlaps(column)) {
                wrong.push(format!("something stands on the grate at {p:?}"));
            }
            if l.things.iter().any(|t| t.item.size().1 > 0.06 && t.bounds().overlaps(column)) {
                wrong.push(format!("rubbish on the grate at {p:?}"));
            }
        }
        for (p, out) in VALVES {
            let back = wall(&l.w, p, out * -1.);
            if back > 0.3 {
                wrong.push(format!("the valve at {p:?} hangs {back} m off the wall"));
            }
            if l.w.iter().any(|b| matches!(b.kind, Kind::Glass | Kind::Door | Kind::Rail) && b.ray(p, out * -1.) < 0.4) {
                wrong.push(format!("the valve at {p:?} is in front of a window"));
            }
            let room = wall(&l.w, p, out);
            if room < 1.9 {
                wrong.push(format!("only {room} m in front of the valve at {p:?}"));
            }
            let me = Block { p: p - Y * 0.1, h: V(0.2, 1., 0.2), kind: Kind::Body };
            for t in l.things.iter().filter(|t| t.bounds().overlaps(me)) {
                wrong.push(format!("a {:?} in front of the valve at {p:?}", t.item));
            }
            for d in l.doors.iter().filter(|d| (d.shut.p - p).len() < 1.6) {
                wrong.push(format!("a door at {:?} next to the valve at {p:?}", d.shut.p));
            }
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    #[test]
    fn a_valve_bursts_hides_and_recovers() {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        let (p, out) = VALVES[1];
        let (a, b) = (p + out * 1.7 - Z * 5., p + out * 1.7 + Z * 5.);
        assert!(!g.fogged(a, b));
        g.jolt(p + out * 0.1, 0.4);
        run(&mut g, 1.5);
        assert!(g.fogged(a, b), "nobody sees through it");
        assert!(g.hissing(p + out * 3.));
        assert!(!g.ready(1));
        run(&mut g, BLOW);
        assert!(!g.fogged(a, b));
        run(&mut g, REFILL + 1.);
        assert!(g.ready(1));
    }

    #[test]
    fn steam_staggers_a_guard_but_hurts_nobody_for_good() {
        let mut g = Game::new();
        g.menu = false;
        let mut guard = g.guards.iter().find(|p| p.role == Role::Guard).unwrap().clone();
        let (p, out) = VALVES[1];
        guard.b = body(V(p.0, UNDER, p.2) + out * 1.4);
        g.guards.truncate(1);
        g.guards.push(guard);
        // By hand: there is time to walk away first.
        g.unscrew(1);
        run(&mut g, 0.8);
        assert!(g.guards[1].stun <= 0.);
        run(&mut g, 0.8);
        assert!(g.guards[1].stun > 0. && g.guards[1].up());
        assert_eq!(g.tally.kills, 0);
    }

    #[test]
    fn a_grate_hides_whoever_stands_in_it() {
        let mut g = Game::new();
        let mut guard = g.guards.iter().find(|p| p.role == Role::Guard).unwrap().clone();
        let p = GRATES[1];
        guard.b = body(p + V(0., 0., 6.));
        guard.face = Z * -1.;
        g.guards.truncate(1);
        g.guards.push(guard);
        g.light = 1.;
        g.b.p = p + X * 2.2;
        let scene = g.scene();
        let seen = g.notice(1, &scene);
        g.b.p = p;
        assert!(seen > 0. && g.notice(1, &scene) == 0. && g.shrouded());
    }
}

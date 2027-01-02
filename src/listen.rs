//! Describes the player's surroundings to the sound system, once per frame.
//!
//! The mixer knows nothing about rooms, guards or machines. This file answers its
//! questions from the state of the game: how big is this room, how high up are we,
//! how much trouble is the player in, and which machines are humming nearby?
use super::*;
use audio::{Ambience, Hum};
use std::sync::OnceLock;

/// How much of the wind of a fall a flat-out sprint has in the ears (audio/rush.rs).
const SPRINT_WIND: f32 = 0.22;
/// Machines farther away than this are not worth mixing.
const EARSHOT: f32 = 15.;
/// Most machines heard at once. More would blur into noise.
const CHOIR: usize = 7;

/// A machine built into the level that makes a constant sound.
struct Source {
    p: V,
    hum: Hum,
    gain: f32,
    /// Falls silent when this circuit is cut.
    circuit: Option<Circuit>,
}

/// Every humming thing in the level, collected once.
fn sources() -> &'static [Source] {
    static LIST: OnceLock<Vec<Source>> = OnceLock::new();
    LIST.get_or_init(|| {
        let l = level();
        // The circuit that feeds a place is that of the nearest lamp in the same
        // room. Each lamp knows the box of the room it lights.
        let circuit = |p: V| {
            l.lamps
                .iter()
                .filter(|lamp| {
                    p.0 >= lamp.min.0 && p.0 <= lamp.max.0
                        && p.1 >= lamp.min.1 && p.1 <= lamp.max.1
                        && p.2 >= lamp.min.2 && p.2 <= lamp.max.2
                })
                .min_by(|a, b| (a.p - p).len().total_cmp(&(b.p - p).len()))
                .map(|lamp| lamp.circuit)
        };
        let mut out: Vec<Source> = Vec::new();
        // Furniture is solid as well, but a sofa does not hum.
        let furniture: Vec<V> = l.things.iter().map(|t| t.bounds().p).collect();
        for b in &l.w {
            if b.kind == Kind::Prop && furniture.iter().any(|p| (*p - b.p).len() < 0.01) {
                continue;
            }
            let (hum, gain) = match b.kind {
                Kind::Rack => (Hum::Servers, 0.55),
                Kind::Machine | Kind::Prop => (Hum::Fan, 0.4),
                Kind::Core => (Hum::Transformer, 0.7),
                Kind::Stall => (Hum::Neon, 0.35),
                _ => continue,
            };
            // Neighbouring racks count as one, or an aisle would be deafening.
            if out.iter().any(|s| s.hum == hum && (s.p - b.p).len() < 5.) {
                continue;
            }
            out.push(Source { p: b.p, hum, gain, circuit: circuit(b.p) });
        }
        // The furniture of the back rooms that has a motor or a transformer in it.
        for unit in backrooms::UNITS {
            use backrooms::What;
            let (hum, gain) = match unit.what {
                What::Pump => (Hum::Fan, 0.6),
                What::Vending => (Hum::Neon, 0.4),
                What::Grow | What::Console => (Hum::Neon, 0.25),
                _ => continue,
            };
            let p = unit.at + Y;
            if !out.iter().any(|s| s.hum == hum && (s.p - p).len() < 4.) {
                out.push(Source { p, hum, gain, circuit: circuit(p) });
            }
        }
        // The glasses with the unclaimed memories.
        if let Some(p) = level::plans::gear::hum() {
            out.push(Source { p, hum: Hum::Transformer, gain: 0.4, circuit: circuit(p) });
        }
        for d in &l.devices {
            if matches!(d.kind, Gadget::Breaker | Gadget::Generator) {
                let gain = if d.kind == Gadget::Generator { 1. } else { 0.4 };
                out.push(Source { p: d.p, hum: Hum::Transformer, gain, circuit: Some(d.circuit) });
            }
        }
        // Steam rising from the street is only a whisper.
        for p in steam::GRATES {
            out.push(Source { p: p + Y * 0.2, hum: Hum::Steam, gain: 0.22, circuit: None });
        }
        // The quarter around the start: pumps, kitchens, strip lights, dripping taps.
        let quarter = level::westside::hums().into_iter().chain(level::eastside::hums()).chain(level::midway::hums());
        for (p, hum, gain) in quarter {
            let power = !matches!(hum, Hum::Water | Hum::Steam);
            out.push(Source { p, hum, gain, circuit: power.then_some(Circuit::Street) });
        }
        for (a, b) in &l.pools {
            out.push(Source { p: (*a + *b) * 0.5, hum: Hum::Water, gain: 0.5, circuit: None });
        }
        out
    })
}

impl Game {
    /// Everything the mixer wants to know about this moment.
    pub fn ambience(&self, paused: bool) -> Ambience {
        let ear = self.ear();
        // Outside of every named zone counts as open air.
        let (open, echo) = self.zone_at(ear).map_or((1., 0.1), |z| (z.open, z.echo));
        let open = open.max(self.draught(ear));
        let live = Circuit::ALL.iter().filter(|c| self.live(**c)).count();
        // The machines that matter, nearest first.
        let mut near: Vec<(f32, &Source)> = sources()
            .iter()
            .filter(|s| s.circuit.is_none_or(|c| self.live(c)))
            .map(|s| ((s.p - ear).len(), s))
            .filter(|s| s.0 < EARSHOT)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut hums: Vec<(V, Hum, f32, f32)> = near
            .into_iter()
            .take(CHOIR)
            .map(|(_, s)| (s.p, s.hum, s.gain, self.muffle(ear, s.p)))
            .collect();
        for (i, (p, _)) in steam::VALVES.iter().enumerate() {
            let loud = self.hiss(i);
            if loud > 0. && (*p - ear).len() < EARSHOT {
                hums.push((*p, Hum::Steam, loud, self.muffle(ear, *p)));
            }
        }
        // Radios run on batteries.
        for (i, r) in self.radios.iter().enumerate() {
            let p = radio::heart(i);
            if (p - ear).len() < EARSHOT * 1.6 {
                let ((music, crackle), wall) = (r.volume(), self.muffle(ear, p));
                if let Some(k) = r.station.filter(|_| music > 0.) {
                    hums.push((p, Hum::Radio(k), music, wall));
                }
                if crackle > 0. {
                    hums.push((p, Hum::Crackle, crackle, wall));
                }
            }
        }
        for (i, p) in hearth::HEARTHS.iter().enumerate() {
            if self.burning(i) && (*p - ear).len() < EARSHOT {
                let p = *p + Y * hearth::RIM;
                hums.push((p, Hum::Fire, 0.6, self.muffle(ear, p + Y * 0.3)));
            }
        }
        // Bigger fires, the closest few.
        let mut fires: Vec<&blaze::Fire> = self.fires.iter().filter(|f| f.gap(ear) < EARSHOT).collect();
        fires.sort_by(|a, b| a.gap(ear).total_cmp(&b.gap(ear)));
        for f in fires.into_iter().take(4) {
            let p = f.mid() + Y * f.h.1;
            hums.push((p, Hum::Fire, 1.1 * f.vigor(), self.muffle(ear, p + Y * 0.2)));
        }
        // Sprinklers, and the bell that comes with them.
        if self.bell > 0. {
            let mut wet: Vec<V> = sprinkle::heads().iter().zip(&self.nozzles).filter(|(_, n)| n.left > 0.).map(|(h, _)| h.p - Y * 1.4).collect();
            wet.sort_by(|a, b| (*a - ear).len().total_cmp(&(*b - ear).len()));
            for p in wet.into_iter().take(4) {
                hums.push((p, Hum::Shower, 0.6, self.muffle(ear, p)));
            }
            // One bell next to every red box on that storey.
            let boxes = sprinkle::buttons().iter().map(|&i| level().things[i].p + Y * 0.8).filter(|p| self.evacuated(*p - Y));
            if let Some(p) = boxes.chain([self.bell_at + Y]).min_by(|a, b| (*a - ear).len().total_cmp(&(*b - ear).len())) {
                hums.push((p, Hum::Bell, 0.7 * self.bell.min(1.), self.muffle(ear, p)));
            }
        }
        // Sirens sound from the cameras of the building that raised them.
        if self.alarm > 0. {
            let siren = (0..self.cams.len())
                .filter(|&i| self.live(self.cams[i].circuit))
                .map(|i| self.cams[i].p)
                .min_by(|a, b| (*a - ear).len().total_cmp(&(*b - ear).len()));
            if let Some(p) = siren {
                hums.push((p, Hum::Alarm, (self.alarm / 4.).min(1.) * 0.7, self.muffle(ear, p)));
            }
        }
        Ambience {
            ear,
            yaw: self.yaw,
            indoors: 1. - open,
            underground: (-ear.1 / 3.).clamp(0., 1.),
            height: ear.1.max(0.),
            room: echo,
            tension: self.tension(),
            slow: self.slow > 0.,
            cloaked: self.cloak > 0.,
            paused,
            claps: storm::claps(self.clock),
            power: live as f32 / Circuit::ALL.len() as f32,
            hums,
            arc: (self.arc.on > 0. && !paused).then(|| (self.arc.on, self.arc.at, self.muffle(ear, self.arc.at))),
            piano: ((ear - piano::HEART).len() < 16. && ear.1 > piano::FOOT.1).then_some(self.piano.seated && !paused),
            tuned: self.radio_fills(ear),
            rush: if paused { 0. } else { self.rush() },
            winch: if paused { None } else { self.winch_runs() },
            skid: if paused { None } else { self.skidding() },
            mist: if paused || self.energy < self.glitch_cost() { 0. } else { self.cipher.heard() },
        }
    }

    /// How fast the air goes past the ears: falling, riding down a rope, or running hard.
    fn rush(&self) -> f32 {
        let ease = |a: f32, b: f32, x: f32| {
            let t = ((x - a) / (b - a)).clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        if self.climber.line.is_some() {
            return 0.7 * ease(1., 13., self.climber.pace);
        }
        if self.b.ground {
            // A sprint is fast enough to hear the air: it swells as the run gets up to speed.
            // In a slide the head is down behind the knees and out of it, and the ground is
            // what one hears. Only the own legs count: a lift or a car carries the body
            // without giving it speed, and the claw that drags it along the floor has its
            // own sound.
            if self.grapple.pulls() {
                return 0.;
            }
            let run = SPRINT_WIND * ease(5.6, 8.4, self.b.v.flat().len());
            return if self.slide > 0. { 0.35 * run } else { run };
        }
        if self.climber.on.is_some() {
            return 0.;
        }
        if self.grapple.pulls() || self.grapple.free > 0. {
            return 0.8 * ease(4., grapple::TOP, self.b.v.len());
        }
        // An ordinary jump lands at about 7 m/s and stays silent. A leap at somebody is a roar
        // from the first metre on, and the blow cuts it off (plunge.rs).
        ease(7.5, 27., self.b.v.len()).max(1.6 * self.seized())
    }

    /// How much solid walls dampen a sound on its way to the ear, 0..1.
    pub fn muffle(&self, ear: V, from: V) -> f32 {
        // Stop a little short: the machine itself must not block its own hum.
        let gap = from - ear;
        let far = gap.len();
        if far < 1.5 || visible(&self.w, ear, from - gap * (1.3 / far)) {
            return 0.;
        }
        // Concrete floors stop more than thin partitions do.
        if gap.1.abs() > 3.5 {
            0.85
        } else {
            0.6
        }
    }

    /// How dangerous the moment is: 0 calm, 0.5 being searched for, 1 a fight.
    pub fn tension(&self) -> f32 {
        let ear = self.b.p;
        let alarm = if self.alarm > 0. { 0.6 } else { 0. };
        self.guards
            .iter()
            .filter(|g| g.up() && g.hostile() && g.turned <= 0.)
            .map(|g| {
                let far = (g.b.p - ear).len();
                let level: f32 = match g.mind {
                    Mind::Combat => 1.,
                    Mind::Search => 0.65,
                    Mind::Investigate => 0.5,
                    Mind::Suspicious => 0.35,
                    _ => g.alert * 0.4,
                };
                // Someone excited on another floor is no immediate threat.
                level * (1.4 - far / 40.).clamp(0., 1.)
            })
            .fold(alarm, f32::max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn surroundings_change_between_street_station_and_offices() {
        let mut g = Game::new();
        let street = g.ambience(false);
        assert!(street.indoors < 0.3 && street.underground == 0.);
        g.b.p = V(-34., -6., -12.);
        let station = g.ambience(false);
        assert!(station.indoors > 0.7 && station.underground == 1.);
        assert!(station.room > street.room);
        assert!(station.hums.iter().any(|h| h.1 == Hum::Water));
        g.b.p = V(0., 15., -40.);
        assert!(g.ambience(false).hums.iter().any(|h| h.1 == Hum::Servers));
        // Cut the archive's power: the servers stop humming.
        g.power[Circuit::Archive as usize] = false;
        let servers = |g: &Game| {
            let hums = g.ambience(false).hums;
            hums.into_iter().filter(|h| h.1 == Hum::Servers && h.0 .1 > 14.).count()
        };
        assert_eq!(servers(&g), 0);
        assert!(g.ambience(false).power < 1.);
    }
    /// Kitchen, arcade, hotel, the roof above them, underpass: every place around the start has
    /// a sound of its own right beside whoever stands there. Without power only water and steam are left.
    #[test]
    fn no_place_around_the_start_is_silent() {
        let mut g = Game::new();
        for (p, hum) in [
            (V(15.8, 0., 15.2), Hum::Fan),
            (V(10., 0., 14.), Hum::Transformer),
            (V(14.8, 0., 5.5), Hum::Neon),
            (V(14.4, 4., 1.8), Hum::Fan),
            (V(14.6, 12., 0.9), Hum::Fan),
            (V(-0.7, 0., -15.), Hum::Neon),
            (V(-14., 0., 13.), Hum::Fan),
        ] {
            g.b.p = p;
            let near = |g: &Game, kind: Option<Hum>| {
                let ear = g.eye();
                let all = g.ambience(false).hums;
                all.iter().filter(|h| (h.0 - ear).len() < 6.5 && h.3 < 0.3 && kind.map_or(!matches!(h.1, Hum::Water | Hum::Steam | Hum::Fire | Hum::Radio(_) | Hum::Crackle), |k| h.1 == k)).count()
            };
            assert!(near(&g, Some(hum)) > 0, "{p:?}: {:?}", g.ambience(false).hums);
            let mut dark = g.clone();
            dark.power[Circuit::Street as usize] = false;
            assert_eq!(near(&dark, Some(hum)), 0, "{p:?}");
        }
    }
    #[test]
    fn being_carried_over_the_ground_is_no_sprint_and_has_no_wind() {
        // A lift at full speed: the body stands, the floor moves it.
        let mut g = Game::new();
        g.menu = false;
        (g.b.ground, g.b.v) = (true, Y * 9.);
        assert_eq!(g.ambience(false).rush, 0., "a lift");
        // A sling load or a car moves whoever stands on it without giving him speed.
        let before = g.b.p;
        for _ in 0..60 {
            g.b.p = g.b.p + V(9. / 120., 0., 0.);
            assert_eq!(g.ambience(false).rush, 0., "carried");
        }
        assert!((g.b.p - before).len() > 4.);
        // The claw drags the body over the floor at more than a sprint.
        g.b.v = V(0., 0., -9.);
        assert!(g.ambience(false).rush > 0.12, "a sprint");
        g.grapple.phase = grapple::Phase::Pull;
        assert!(g.grapple.pulls());
        assert_eq!(g.ambience(false).rush, 0., "dragged by the claw");
    }
    #[test]
    fn wind_is_for_falling_and_ropes_not_for_jumps() {
        let mut g = Game::new();
        g.b.ground = false;
        g.b.v = V(5., -7., 0.);
        assert!(g.ambience(false).rush < 0.02, "a running jump");
        g.b.v = Y * -20.;
        let falling = g.ambience(false).rush;
        assert!(falling > 0.4 && g.ambience(true).rush == 0., "{falling}");
        g.b.ground = true;
        assert_eq!(g.ambience(false).rush, 0.);
        // On foot only a sprint is fast enough, and a slide ducks under most of it.
        g.b.v = V(0., 0., -4.8);
        assert_eq!(g.ambience(false).rush, 0., "a jog");
        g.b.v = V(0., 0., -8.);
        let sprint = g.ambience(false).rush;
        assert!(sprint > 0.12 && sprint < 0.3, "{sprint}");
        g.slide = 0.5;
        let slide = g.ambience(false);
        assert!(slide.rush < 0.5 * sprint && slide.rush > 0. && slide.skid.is_some());
        (g.slide, g.b.v) = (0., V(0., 0., 0.));
        g.climber.line = Some((0, 9.));
        g.climber.pace = 12.;
        assert!(g.ambience(false).rush > 0.5);
    }
    #[test]
    fn the_arc_is_reported_only_while_it_burns() {
        let mut g = Game::new();
        assert_eq!(g.ambience(false).arc, None);
        g.arc.on = 0.4;
        g.arc.at = g.eye() + X * 3.;
        assert_eq!(g.ambience(false).arc.map(|a| a.0), Some(0.4));
        assert_eq!(g.ambience(true).arc, None);
    }
    #[test]
    fn tension_follows_the_nearest_threat() {
        let mut g = Game::new();
        assert_eq!(g.tension(), 0.);
        g.guards[1].mind = Mind::Combat;
        g.guards[1].b.p = g.b.p + X * 3.;
        assert_eq!(g.tension(), 1.);
        g.guards[1].sleep = true;
        assert_eq!(g.tension(), 0.);
    }
}

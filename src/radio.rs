//! The radios of the city: turning the dial, what a loud one covers up, and who comes to switch it off.
//!
//! Somebody left a battery radio on in every other corner. USE turns the dial by one station, and
//! after the last one it is off. A radio that the player has touched is loud. That has two sides:
//!
//! * Close to it nobody hears a footstep, just as beside a hissing valve (steam.rs).
//! * It is a nuisance. Guards within earshot come to see who is making that noise, and the first
//!   one to get there switches it off. So it is a lure that does not cost a round, but one that
//!   stands where it stands.
//!
//! What the stations play is in audio/stations.rs. They are on the air whether anybody listens or not, so
//! two radios on one station play the same bar.
use super::*;

/// The stations in the order of the dial: frequency and name.
pub const STATIONS: [(&str, &str); 4] =
    [("88.1", "RHODES AFTER MIDNIGHT"), ("93.4", "THE LAST PIANO"), ("101.9", "UNDERTOW"), ("107.7", "NOBODY IS TALKING")];
/// How far a loud radio is heard by guards, and how often it can bother them, in seconds.
const CARRIES: f32 = 13.;
const NAGS: f32 = 4.;
/// After so many times without anybody coming, the neighbourhood has got used to it.
const USED: u8 = 6;
/// Within so many metres of a loud radio steps are covered.
const COVERS: f32 = 6.;
/// How close somebody has to get to switch it off, and how long the hand takes.
const ARM: f32 = 2.4;
const MOMENT: f32 = 0.9;
/// Seconds of crackling between two stations.
pub const CRACKLE: f32 = 0.55;

data! {
    /// One radio.
    #[derive(Copy, Debug, PartialEq)]
    struct Radio {
        /// Which station, or none if it is off.
        station: Option<usize>,
        /// Turned up by the player.
        loud: bool,
        /// Seconds since somebody last touched the dial.
        since: f32,
        /// Seconds until it can bother somebody again.
        lull: f32,
        /// How often it has bothered them so far.
        nags: u8,
        /// How long somebody has been reaching for the switch.
        hand: f32,
    }
}

/// All of them, in the order of `Game::radios`.
pub fn sets() -> &'static [clutter::Thing] {
    static LIST: std::sync::OnceLock<Vec<clutter::Thing>> = std::sync::OnceLock::new();
    LIST.get_or_init(|| level().things.iter().filter(|t| t.item == clutter::Piece::Boombox).copied().collect())
}
/// The middle of one of them.
pub fn heart(i: usize) -> V {
    sets()[i].bounds().p
}
/// As the city left them tonight: all on, not all on the same station.
pub fn tuned() -> Vec<Radio> {
    // The first two stations are the quiet ones. The other two have to be found.
    (0..sets().len()).map(|i| Radio { station: Some(i % 2), loud: false, since: 99., lull: 0., nags: 0, hand: 0. }).collect()
}

impl Radio {
    /// How loud the station and the crackling are at this moment.
    pub fn volume(&self) -> (f32, f32) {
        let gone = self.since / CRACKLE;
        let level = if self.loud { 1. } else { 0.5 };
        let music = if self.station.is_some() { level * ((gone - 0.5) * 2.).clamp(0., 1.) } else { 0. };
        // Off is off: only a short click of static.
        let long = if self.station.is_some() { 1. } else { 0.3 };
        (music, 0.55 * (1. - gone / long).clamp(0., 1.))
    }
    fn blares(&self) -> bool {
        self.loud && self.station.is_some()
    }
}

impl Game {
    /// Is this one within sight, and not on the far side of a wall? The thing it stands on does not count.
    pub fn tunable(&self, i: usize) -> bool {
        let (eye, at) = (self.eye(), heart(i));
        let to = at - eye;
        to.len() < 2.6 && visible(&self.w, eye, eye + to * (1. - 0.45 / to.len().max(0.5)))
    }
    pub fn dial_hint(&self, i: usize) -> &'static str {
        match self.radios[i].station {
            None => "SWITCH ON THE RADIO",
            Some(k) if k + 1 == STATIONS.len() => "SWITCH OFF THE RADIO",
            Some(_) => "TURN THE DIAL",
        }
    }
    /// The USE key at a radio: the next station, or off after the last one.
    pub fn turn_dial(&mut self, i: usize) {
        let r = &mut self.radios[i];
        r.station = match r.station {
            None => Some(0),
            Some(k) => Some(k + 1).filter(|k| *k < STATIONS.len()),
        };
        (r.loud, r.since, r.lull, r.nags) = (true, 0., 1.2, 0);
        let station = r.station;
        self.sounds.push(Cue::Dial(heart(i)));
        match station {
            Some(k) => self.say(&format!("{}   /   {}", STATIONS[k].0, STATIONS[k].1)),
            None => self.say("RADIO OFF"),
        }
    }
    /// Does a loud radio cover a small noise at this place?
    pub fn drowned(&self, p: V) -> bool {
        self.radios.iter().enumerate().any(|(i, r)| r.blares() && (heart(i) - p).len() < COVERS)
    }
    /// How much the nearest radio fills the place around an ear, 0 to 1.
    pub fn radio_fills(&self, ear: V) -> f32 {
        let near = |(i, r): (usize, &Radio)| {
            let far = (heart(i) - ear).len();
            let reach = if r.loud { 9. } else { 4.5 };
            if far > reach { 0. } else { r.volume().0.min(0.5) * 2. * ((reach - far) / (reach * 0.55)).min(1.) * (1. - 0.8 * self.muffle(ear, heart(i))) }
        };
        self.radios.iter().enumerate().map(near).fold(0., f32::max)
    }
    /// An EMP round close by: silence.
    pub fn silence_radios(&mut self, p: V, reach: f32) {
        for i in 0..self.radios.len() {
            if (heart(i) - p).len() < reach {
                self.radios[i] = Radio { station: None, loud: false, since: 99., lull: 0., nags: 0, hand: 0. };
            }
        }
    }
    /// Time goes by. Loud ones get on somebody's nerves, and whoever has come because of that ends it.
    pub fn hear_radios(&mut self, dt: f32) {
        for i in 0..self.radios.len() {
            let r = &mut self.radios[i];
            r.since = (r.since + dt).min(99.);
            if !r.blares() {
                continue;
            }
            r.lull -= dt;
            let at = heart(i);
            if r.lull <= 0. && r.nags < USED {
                (r.lull, r.nags) = (NAGS, r.nags + 1);
                self.noise.push((at, CARRIES));
            }
            // Only people who are on duty and not busy with something worse. Whether they came because
            // of the noise or only walk past makes no difference: nobody can stand it.
            let there = |g: &Guard| {
                g.hostile() && !g.machine() && g.role != Role::Hunter && g.stun <= 0.
                    && matches!(g.mind, Mind::Routine | Mind::Suspicious | Mind::Investigate | Mind::Search)
                    && (g.b.p - at).flat().len() < ARM && (-0.4..2.2).contains(&(at.1 - g.b.p.1))
            };
            let near = self.guards.iter().any(|g| g.up() && there(g));
            let r = &mut self.radios[i];
            r.hand = if near { r.hand + dt } else { 0. };
            if r.hand > MOMENT {
                (r.station, r.loud, r.since, r.hand) = (None, false, 0., 0.);
                self.sounds.push(Cue::Dial(at));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::run;
    use crate::world::Use;
    const DT: f32 = 1. / 120.;

    /// A game in front of radio `i`, looking at it, if there is a place to stand.
    fn at(i: usize) -> Option<Game> {
        let mut g = Game::new();
        (g.menu, g.cheats.unseen) = (false, true);
        g.no_radio();
        g.loot.clear();
        let to = heart(i);
        for k in 0..32 {
            let turn = k as f32 * std::f32::consts::TAU / 16.;
            let far = if k < 16 { 1.0 } else { 1.4 };
            let p = V(to.0 + turn.sin() * far, to.1, to.2 + turn.cos() * far);
            // Down to the floor there.
            let Some(floor) = footing::floor_below(&g.w, p + Y * 0.6) else { continue };
            let p = V(p.0, floor + 0.01, p.2);
            if to.1 - floor > 2. || g.w.iter().any(|b| b.overlaps(bounds(p, HUMAN))) {
                continue;
            }
            g.b = body(p);
            g.b.ground = true;
            let d = (to - g.eye()).unit();
            (g.yaw, g.pitch) = (d.0.atan2(-d.2), d.1.asin());
            if g.target_use() == Some(Use::Tune(i)) {
                return Some(g);
            }
        }
        None
    }

    #[test]
    fn most_radios_can_be_reached_and_the_dial_goes_round() {
        let ready: Vec<usize> = (0..sets().len()).filter(|&i| at(i).is_some()).collect();
        println!("{} of {} radios can be tuned: {ready:?}", ready.len(), sets().len());
        for i in 0..sets().len() {
            println!("{i}: {:?} {}", heart(i), ready.contains(&i));
        }
        assert!(ready.len() * 4 >= sets().len() * 3, "only {ready:?} of {}", sets().len());
        let mut g = at(ready[0]).unwrap();
        let i = ready[0];
        g.radios[i].station = None;
        for k in 0..STATIONS.len() {
            g.interact();
            assert_eq!(g.radios[i].station, Some(k));
            assert!(g.msg.contains(STATIONS[k].1));
        }
        g.interact();
        assert_eq!((g.radios[i].station, g.target_use()), (None, Some(Use::Tune(i))));
        assert_eq!(g.dial_hint(i), "SWITCH ON THE RADIO");
    }

    #[test]
    fn a_station_fades_in_after_the_crackling() {
        let mut r = Radio { station: Some(2), loud: true, since: 0., lull: 0., nags: 0, hand: 0. };
        let (music, crackle) = r.volume();
        assert!(music == 0. && crackle > 0.5);
        r.since = CRACKLE * 1.1;
        assert_eq!(r.volume(), (1., 0.));
        r.loud = false;
        assert_eq!(r.volume().0, 0.5);
        r.station = None;
        assert_eq!(r.volume(), (0., 0.));
    }

    #[test]
    fn a_loud_radio_covers_steps_and_a_quiet_one_does_not() {
        let mut g = Game::new();
        let p = heart(0) + X * 3.;
        g.radios.iter_mut().for_each(|r| r.loud = false);
        assert!(!g.drowned(p));
        g.radios[0].loud = true;
        assert!(g.drowned(p) && !g.drowned(p + X * 5.));
        g.silence_radios(heart(0), 2.);
        assert!(!g.drowned(p));
    }

    #[test]
    fn a_guard_who_hears_it_comes_and_switches_it_off() {
        let mut came = 0;
        for i in 0..sets().len() {
            let Some(mut g) = at(i) else { continue };
            // One guard eight metres away, wherever there is a way from there.
            let who = g.guards.iter().position(|b| b.role == Role::Guard && b.up()).unwrap();
            let start = g.b.p;
            g.guards.iter_mut().enumerate().filter(|(k, _)| *k != who).for_each(|(_, b)| (b.hp, b.sleep) = (0, false));
            let from = (0..64).find_map(|k| {
                let turn = k as f32 * std::f32::consts::TAU / 16.;
                let p = start + V(turn.sin(), 0., turn.cos()) * (8. - (k / 16) as f32) + Y * 0.02;
                let free = !g.w.iter().any(|b| b.overlaps(bounds(p, HUMAN))) && footing::floor_below(&g.w, p + Y * 0.3).is_some_and(|y| p.1 - y < 0.3);
                (free && level().nav.path(p, start).is_some_and(|w| w.len() < 9)).then_some(p)
            });
            let Some(from) = from else {
                println!("radio {i}: nowhere to come from");
                continue;
            };
            g.guards[who].b = body(from);
            g.interact();
            // The player is gone: nothing here is about them. (UNSEEN also mutes what is close to them.)
            g.b = Game::new().b;
            if (g.b.p - heart(i)).len() < 4. {
                continue;
            }
            let mut long = 0.;
            while g.radios[i].loud && long < 30. {
                run(&mut g, 0.5);
                long += 0.5;
            }
            let b = &g.guards[who];
            println!("radio {i} at {:?}, guard from {from:?} {:?} at {:?} goes to {:?} waits {:.1}: {} after {long} s", heart(i), b.mind, b.b.p, b.known, b.wait, if g.radios[i].loud { "still on" } else { "off" });
            came += !g.radios[i].loud as usize;
            if !g.radios[i].loud {
                assert_eq!(g.radios[i].station, None);
            }
        }
        assert!(came >= 5, "only {came} were switched off");
    }

    #[test]
    fn the_soundtrack_makes_room_only_close_to_a_radio_that_plays() {
        let mut g = Game::new();
        let i = sets().iter().position(|s| s.p.1 > 20.).unwrap();
        g.radios[i] = Radio { station: Some(1), loud: true, since: 9., lull: 0., nags: 0, hand: 0. };
        let ear = heart(i) + Y * 1.2;
        assert!(g.radio_fills(ear) > 0.9);
        assert_eq!(g.radio_fills(ear + Y * 30.), 0.);
        g.radios[i].station = None;
        assert_eq!(g.radio_fills(ear), 0.);
    }

    #[test]
    fn nobody_is_bothered_for_ever() {
        let mut g = Game::new();
        g.menu = false;
        g.guards.clear();
        g.radios[0].loud = true;
        let mut heard = 0;
        for _ in 0..(60. / DT) as usize {
            g.noise.clear();
            g.hear_radios(DT);
            heard += g.noise.iter().filter(|n| n.0 == heart(0)).count();
        }
        assert_eq!(heard, USED as usize);
    }
}

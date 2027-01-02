//! Parked cars, and their alarms.
//!
//! Nobody has driven them for years, and nobody has told their batteries. Hit one,
//! shoot it, land on its roof or push it with Impulse, and it cries for help: the
//! horn, all four signals, and everybody nearby comes to see who did it.
//!
//! That is a loud and cheap distraction with three limits. The battery is only
//! good for `CHARGE` alarms, there is a rest between two of them, and the first
//! guard who reaches the car hits it until it stops. An EMP round empties the
//! battery at once.
//!
//! `Game::motors` holds the state of every car. Around them stands what will never drive
//! again: `WRECKS`, and what has two wheels (`BIKES`). garage.rs draws all of it.
use super::*;
use crate::clutter::Piece;
use level::{Form, Lamp, SIGNAL};

/// Where the cars with an alarm stand: x and z of the middle, and the way the bonnet points.
pub const CARS: [(f32, f32, f32); 3] = [
    // Behind the market camp, below a cover.
    (28.5, -61.6, 184.),
    // Pushed against the railing of the west alley.
    (-28.55, -42.6, 2.),
    // Beside the canteen, the first one everybody meets. North of it people jump down from the
    // terrace, south of it is the door.
    (-5.12, 9.78, 2.5),
];
/// What stands there, and what its grey paint is mixed with.
const KINDS: [(Piece, V); CARS.len()] = [
    (Piece::Car, V(1., 1., 1.)),
    (Piece::Saloon, V(0.40, 0.12, 0.13)),
    (Piece::Saloon, V(0.17, 0.25, 0.25)),
];
/// Colour of the paint of a car with an alarm, for garage.rs.
pub fn dye(i: usize) -> V {
    KINDS[i].1
}
/// Cars nobody will ever start again: x, height and z of the middle, the way they look. What
/// stands higher than the road stands on blocks (`garage::blocks`).
pub const WRECKS: [(Piece, V, f32); 4] = [
    (Piece::Sedan, V(-28.35, 0.17, -48.35), 178.),
    (Piece::Minivan, V(28.4, 0., -51.6), 2.),
    (Piece::Mailcar, V(29.2, 0., 21.6), 177.),
    (Piece::Tricycle, V(-21.95, 0., 1.15), 4.),
];
/// What two wheels are left: the same, without the height.
const BIKES: [(Piece, f32, f32, f32); 3] = [
    (Piece::Scooter, 5.9, 11.12, 5.),
    (Piece::Moped, 5.95, 1.35, 176.),
    // The bicycle has no stand: it leans with its handlebar and saddle against the two pillars
    // of the repair shop (their west face is at x 7.28), 10 degrees over. It leans to its left,
    // so it has to look south for that.
    (Piece::Bicycle, 6.83, 7.40, 1.),
];
/// Half the size of a car. They stand nearly straight, so the box is straight.
const BODY: V = V(0.93, 0.70, 2.20);
/// What one bumps into: middle and half size of some boxes, for a vehicle that looks south.
fn boxes(item: Piece) -> &'static [(V, V)] {
    match item {
        Piece::Saloon => &[(V(0., 0.46, 0.), V(0.84, 0.46, 2.16)), (V(0., 1.08, -0.38), V(0.66, 0.20, 0.86))],
        Piece::Sedan => &[(V(0., 0.48, 0.), V(0.88, 0.48, 2.36)), (V(0., 1.14, -0.30), V(0.68, 0.19, 1.20))],
        // One door hangs open.
        Piece::Minivan => &[
            (V(0.45, 0.55, 0.), V(0.92, 0.55, 2.38)),
            (V(0.45, 1.39, -0.70), V(0.80, 0.29, 1.62)),
            (V(-0.74, 0.98, 0.70), V(0.26, 0.68, 0.22)),
            (V(-1.18, 0.98, 0.36), V(0.22, 0.68, 0.20)),
        ],
        Piece::Mailcar => &[(V(0., 0.52, 0.), V(0.82, 0.52, 1.66)), (V(0., 1.33, -0.45), V(0.82, 0.29, 1.20))],
        Piece::Tricycle => &[(V(0., 0.50, 0.), V(0.66, 0.50, 1.55)), (V(0., 1.40, 0.12), V(0.62, 0.42, 0.60))],
        Piece::Scooter | Piece::Moped => &[(V(0., 0.45, 0.), V(0.22, 0.45, 0.80))],
        Piece::Bicycle => &[(V(0., 0.50, 0.), V(0.17, 0.50, 0.86))],
        _ => &[],
    }
}
/// Seconds an alarm lasts, and the pause before the next one can start.
const WAIL: f32 = 11.2;
const REST: f32 = 5.;
/// Alarms in one battery.
const CHARGE: i32 = 3;
/// Time from one blow of the horn to the next. The recording has the same rhythm.
const BEAT: f32 = 0.66;
/// How far away it is heard. Below 17, because from there on people run for cover.
const LOUD: f32 = 16.5;
/// The two ends of a car carry a light each, this far from its middle.
const ENDS: [f32; 2] = [-2.45, 2.45];

data! {
    /// What a car is up to.
    #[derive(Copy, Debug, PartialEq)]
    struct Motor {
        /// Counts down through the alarm and the rest after it. 0 when it is quiet
        /// and ready.
        wail: f32,
        /// Alarms left in the battery.
        charge: i32,
    }
}
impl Motor {
    pub const FULL: Motor = Motor { wail: 0., charge: CHARGE };
    /// Seconds since the alarm went off, if it still sounds.
    fn age(&self) -> Option<f32> {
        (self.wail > REST).then_some(WAIL + REST - self.wail)
    }
    /// Are the signals on at this moment? They blink with the horn.
    pub fn flash(&self) -> bool {
        self.age().is_some_and(|t| t % BEAT < BEAT * 0.52)
    }
}

/// The middle of a car, on the ground.
pub fn spot(i: usize) -> V {
    V(CARS[i].0, 0., CARS[i].1)
}
fn body(i: usize) -> Block {
    Block { p: spot(i) + Y * BODY.1, h: BODY, kind: Kind::City }
}
/// The driver's door: somewhere to stand, on the side away from the wall.
fn door(i: usize) -> V {
    spot(i) - X * (CARS[i].0.signum() * (BODY.0 + 0.5)) + Y
}
/// The corner lights for plumes.rs, and whether they shine through a cover.
pub fn signals(i: usize) -> ([V; 4], bool) {
    let covered = KINDS[i].0 == Piece::Car;
    // Where the lenses of the saloon are: in front, and behind.
    let (front, back) = if covered { (V(0.72, 0.66, 2.18), V(0.72, 0.66, -2.18)) } else { (V(0.73, 0.62, 2.12), V(0.63, 0.645, -2.17)) };
    let (s, c) = CARS[i].2.to_radians().sin_cos();
    let at = |x: f32, p: V| spot(i) + V(c * x * p.0 + s * p.2, p.1, c * p.2 - s * x * p.0);
    ([at(1., front), at(-1., front), at(1., back), at(-1., back)], covered)
}
/// Distance from a point to the closest part of a car.
fn gap(i: usize, p: V) -> f32 {
    let (d, h) = (p - body(i).p, BODY);
    V((d.0.abs() - h.0).max(0.), (d.1.abs() - h.1).max(0.), (d.2.abs() - h.2).max(0.)).len()
}

/// Put everything on wheels into the level, with the lamps that light the road when they blink.
pub fn park(l: &mut Level) {
    let mut stand = |item: Piece, p: V, degrees: f32| {
        let turn = degrees.to_radians();
        l.things.push(clutter::Thing { item, p, turn, fit: clutter::Fit::Free });
        let (s, c) = turn.sin_cos();
        for &(mid, h) in boxes(item) {
            let at = p + V(c * mid.0 + s * mid.2, mid.1, c * mid.2 - s * mid.0);
            // The straight box around the slanted one, a little slimmer.
            let wide = V(c.abs() * h.0 + s.abs() * h.2, h.1, c.abs() * h.2 + s.abs() * h.0);
            l.w.push(Block { p: at, h: V(wide.0 * 0.96, wide.1, wide.2 * 0.96), kind: Kind::Prop });
        }
    };
    for (item, p, degrees) in WRECKS {
        stand(item, p, degrees);
    }
    for (item, x, z, degrees) in BIKES {
        stand(item, V(x, 0., z), degrees);
    }
    for (i, &(x, z, turn)) in CARS.iter().enumerate() {
        if KINDS[i].0 != Piece::Car {
            stand(KINDS[i].0, V(x, 0., z), turn);
        }
    }
    for (i, &(x, z, turn)) in CARS.iter().enumerate() {
        if KINDS[i].0 == Piece::Car {
            clutter::put(l, 0., &[(Piece::Car, x, z, turn)]);
        }
        for end in ENDS {
            let p = spot(i) + V(0., 0.72, end);
            l.lamps.push(Lamp {
                p,
                color: 0xff9420,
                reach: 7.,
                // Through a cover comes less than half of it.
                power: if KINDS[i].0 == Piece::Car { 0.22 } else { 0.5 },
                circuit: Circuit::Street,
                min: p - V(7., 0.9, 7.),
                max: p + V(7., 4., 7.),
                form: Form::Bulb,
                flicker: SIGNAL,
            });
        }
    }
}

impl Game {
    /// Is this lamp part of a car that blinks right now?
    pub fn signalling(&self, lamp: usize) -> bool {
        let p = level().lamps[lamp].p;
        (0..CARS.len()).any(|i| self.motors[i].flash() && (spot(i) - p).flat().len() < 3.)
    }
    /// Would this car make a noise if somebody kicked it?
    pub fn touchy(&self, i: usize) -> bool {
        self.motors[i].wail <= 0. && self.motors[i].charge > 0
    }
    /// The point of a car closest to the player's eyes, to aim a kick at.
    pub fn flank(&self, i: usize) -> V {
        let (e, b) = (self.eye(), body(i));
        let near = |e: f32, p: f32, h: f32| e.clamp(p - h, p + h);
        V(near(e.0, b.p.0, b.h.0), near(e.1, 0.75, 0.25), near(e.2, b.p.2, b.h.2))
    }
    /// Something struck the scenery at `p`. A car within `reach` takes offence.
    pub fn startle(&mut self, p: V, reach: f32) {
        for i in 0..CARS.len() {
            if gap(i, p) < reach && self.touchy(i) {
                self.motors[i].charge -= 1;
                self.motors[i].wail = WAIL + REST + 1e-3;
            }
        }
    }
    /// An electromagnetic pulse at `p`: whatever is left in the battery is gone.
    pub fn drain(&mut self, p: V, reach: f32) {
        for i in 0..CARS.len() {
            if gap(i, p) < reach {
                self.motors[i] = Motor { wail: 0., charge: 0 };
            }
        }
    }
    /// Sound the horns, and let somebody put an end to it.
    pub fn honk(&mut self, dt: f32) {
        for i in 0..CARS.len() {
            let before = self.motors[i];
            if before.wail <= 0. {
                continue;
            }
            self.motors[i].wail = (before.wail - dt).max(0.);
            let Some(age) = self.motors[i].age() else { continue };
            // One blow of the horn at the start of every beat.
            let last = before.age().unwrap_or(-1.);
            if last < 0. || (age / BEAT).floor() > (last / BEAT).floor() {
                self.sounds.push(Cue::Honk(spot(i) + Y * 1.2));
                self.noise.push((door(i), LOUD));
            }
            // The guard who gets there first knows this car.
            let done = self.guards.iter().position(|g| {
                g.up() && g.hostile() && !g.machine() && g.stun <= 0. && g.mind != Mind::Combat && age > 2.5 && gap(i, g.b.p) < 1.25
            });
            if let Some(k) = done {
                self.motors[i].wail = REST;
                self.sounds.push(Cue::Chirp(spot(i) + Y));
                // Case closed, back to the round. Unless there was more to see.
                if self.guards[k].alert < 0.3 {
                    self.think(k, Mind::Routine);
                    self.guards[k].attention = 0.;
                    if self.chat.is_none() && self.on_air.is_none() {
                        self.address(k, "aside.car", None);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Use;
    const DT: f32 = 1. / 120.;

    fn quiet() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.no_radio();
        g
    }

    #[test]
    fn a_bump_sets_it_off_until_the_battery_is_flat() {
        for i in 0..CARS.len() {
            let mut g = quiet();
            for who in &mut g.guards {
                who.hp = 0;
            }
            g.startle(spot(i) + V(0., 0.8, 4.), 0.5);
            assert!(g.touchy(i), "nothing touched car {i}");
            for n in 0..CHARGE {
                g.startle(spot(i) + Y * 1.4, 0.3);
                let (mut horn, mut lit, mut dark) = (0, 0, 0);
                let lamp = level().lamps.iter().position(|l| l.flicker == SIGNAL && (l.p - spot(i)).len() < 3.).unwrap();
                for _ in 0..((WAIL + REST + 0.1) / DT) as usize {
                    g.sounds.clear();
                    g.honk(DT);
                    horn += g.sounds.iter().filter(|c| matches!(c, Cue::Honk(_))).count();
                    if g.lit(lamp) { lit += 1 } else { dark += 1 }
                    // Hitting it again does not make it louder.
                    if g.motors[i].wail > 0. {
                        g.startle(spot(i), 1.);
                    }
                }
                assert!((16..19).contains(&horn), "{horn} blows of the horn");
                assert!(lit > 500 && dark > 500, "{lit} ticks on, {dark} off");
                assert_eq!(g.motors[i].charge, CHARGE - 1 - n);
                assert_eq!(g.motors[i].wail, 0.);
            }
            g.startle(spot(i), 1.);
            assert_eq!(g.motors[i].wail, 0., "the battery should be flat");
        }
    }

    #[test]
    fn it_can_be_kicked_shot_shoved_and_landed_on() {
        for i in 0..CARS.len() {
            let mut g = quiet();
            let out = door(i).flat() - spot(i);
            g.b.p = spot(i) + out * 1.35;
            let to = (g.flank(i) - g.eye()).unit();
            g.yaw = to.0.atan2(-to.2);
            g.pitch = to.1.asin();
            assert!(matches!(g.target_use(), Some(Use::Kick(k)) if k == i), "car {i} can't be kicked");
            // The launcher, from across the road.
            g.ammo = g.ammo.map(|_| 5);
            g.attack(false);
            assert!(!g.touchy(i), "a shot did nothing to car {i}");
            // Impulse.
            g.motors[i] = Motor::FULL;
            let from = g.eye();
            g.blast(from, true);
            assert!(!g.touchy(i), "Impulse did nothing to car {i}");
            // A jump from above.
            g.motors[i] = Motor::FULL;
            g.b.p = spot(i) + Y * 4.;
            g.b.v = O;
            g.b.ground = false;
            crate::tests::run(&mut g, 1.5);
            assert!(!g.touchy(i), "landing did nothing to car {i}, player at {:?}", g.b.p);
            // Electronics are electronics.
            g.drain(spot(i) + Y * 3., 6.);
            assert_eq!(g.motors[i], Motor { wail: 0., charge: 0 });
        }
    }

    #[test]
    fn a_guard_comes_and_shuts_it_up() {
        for i in 0..CARS.len() {
            let mut g = quiet();
            // The player is far away, behind houses. One guard is near enough to hear it.
            g.b.p = if CARS[i].0.abs() < 20. { V(28., 0., -40.) } else { V(0., 0., 20.) };
            let k = g.guards.iter().position(|b| b.role == Role::Guard).unwrap();
            for (n, who) in g.guards.iter_mut().enumerate() {
                if n != k {
                    who.hp = 0;
                }
            }
            g.guards[k].b.p = spot(i) + V(-CARS[i].0.signum() * 4., 0., 9.);
            g.guards[k].b.ground = true;
            g.startle(spot(i) + Y, 1.);
            let mut chirp = false;
            let mut spoke = false;
            for _ in 0..(14. / DT) as usize {
                g.tick(DT, &[0; 512]);
                chirp |= g.sounds.iter().any(|c| matches!(c, Cue::Chirp(_)));
                spoke |= g.speech.iter().any(|s| s.1.starts_with("GUARD: "));
                g.sounds.clear();
            }
            assert!(chirp, "nobody silenced car {i}: guard at {:?} thinks {:?}", g.guards[k].b.p, g.guards[k].mind);
            assert!(spoke, "and nobody complained about it");
        }
    }

    /// Furniture falls onto the highest thing below it, so a bin that is listed where a car
    /// stands now would sit on the roof.
    #[test]
    fn nothing_was_dropped_onto_a_vehicle() {
        let l = level();
        let ours = l.things.iter().filter(|t| t.item.rides());
        for car in ours {
            let high = |t: &&clutter::Thing| t.p.1 > 0.3 && t.p.1 < 2.;
            for t in l.things.iter().filter(|t| !t.item.rides()).filter(high) {
                let size = t.item.size() * 0.5;
                let on = boxes(car.item).iter().any(|&(mid, h)| {
                    let d = t.p - car.p - mid;
                    d.0.abs() < h.0 + size.0 * 0.6 && d.2.abs() < h.2 + size.2 * 0.6 && (t.p.1 - car.p.1 - mid.1 - h.1).abs() < 0.03
                });
                assert!(!on, "{:?} at {:?} lies on the {:?}", t.item, t.p, car.item);
            }
        }
    }
}

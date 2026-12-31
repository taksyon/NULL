//! Continuous sound of the surroundings: weather, city, building and machines.
//!
//! Recorded loops give natural detail, and filtered noise fills in underneath.
//! Noise never repeats, so it hides the moment a loop comes round again. The rain
//! is too loud to be hidden, so it never comes round: see [`Wander`]. Fans, servers, water,
//! steam and fire do the same in two layers that also change level and colour (drift.rs). Each
//! layer has a volume that follows [`Ambience`], and most have two versions: the
//! full sound, and a low-passed one for when there is a wall or roof in between.
//! Walking indoors slides from the first to the second, so rain drops from a hiss
//! overhead to a dull drumming.
use super::bank::{bank, Clip};
use super::cues::Shot;
use super::dsp::{cutoff, smoothstep, Dice, Glide, OnePole, Svf, Tune, BLOCK, RATE};
use super::voice::{hear, Placement};
use super::drift::Drift;
use crate::V;
use super::{stations, Ambience, Hum, Listener};
use std::f32::consts::TAU;

/// A playhead going round a looped recording.
pub struct Looper {
    clip: Clip,
    position: f32,
}

impl Looper {
    /// `phase` 0..1 is where to begin. Two loopers on one clip with different
    /// starts and speeds sound like two separate recordings.
    pub fn new(name: &str, phase: f32) -> Self {
        let clip = bank().clip(name);
        Self {
            position: clip.data.len() as f32 * phase,
            clip,
        }
    }
    /// Move on and read one sample. `speed` 1 is normal pitch.
    #[inline]
    pub fn next(&mut self, speed: f32) -> f32 {
        let length = self.clip.data.len() as f32 - 1.;
        self.position += speed * self.clip.speed;
        if self.position >= length {
            self.position -= length;
        }
        self.clip.read(self.position)
    }
}

/// How long [`Wander`] stays with one stretch of a recording, and how long the change to
/// the next one takes, in seconds.
const STAY: (f32, f32) = (0.7, 2.6);
const CHANGE: f32 = 0.35;

/// A recording that goes on for ever without a rhythm.
///
/// Six seconds of rain played round and round have the same loud drops in the same places.
/// Whoever has noticed that once hears nothing else for the rest of the evening. So the
/// playhead moves to another place every second or two, and the old place fades out while
/// the new one fades in.
pub struct Wander {
    heads: [Looper; 2],
    /// How long it stays, at least and at most, and how long a change takes.
    stay: (f32, f32),
    slow: f32,
    /// Seconds until the next change, and how far the present one has come, 0..1.
    wait: f32,
    change: f32,
}

impl Wander {
    fn new(name: &str, phase: f32) -> Self {
        Self::slow(name, phase, STAY, CHANGE)
    }
    /// The same with times of its own: machines change more slowly than rain (drift.rs).
    pub fn slow(name: &str, phase: f32, stay: (f32, f32), slow: f32) -> Self {
        Self { heads: [0.; 2].map(|_| Looper::new(name, phase)), stay, slow, wait: stay.0, change: 0. }
    }
    /// The next sample, like [`Looper::next`].
    #[inline]
    pub fn next(&mut self, speed: f32, dice: &mut Dice) -> f32 {
        if self.wait > 0. {
            self.wait -= 1. / RATE;
            return self.heads[0].next(speed);
        }
        if self.change <= 0. {
            // Well away from where it is now.
            let length = self.heads[0].clip.data.len() as f32 - 1.;
            self.heads[1].position = (self.heads[0].position + length * dice.range(0.2, 0.8)) % length;
        }
        self.change += 1. / (self.slow * RATE);
        let (from, to) = (self.heads[0].next(speed), self.heads[1].next(speed));
        // Two kinds of noise add up by their power. With these shares it stays the same.
        let sample = from * (1. - self.change).max(0.).sqrt() + to * self.change.min(1.).sqrt();
        if self.change >= 1. {
            self.heads.swap(0, 1);
            (self.wait, self.change) = (dice.range(self.stay.0, self.stay.1), 0.);
        }
        sample
    }
}

/// The kinds of machine. Every machine of a kind shares one sound source,
/// played at the combined volume of all of them. A server hall with thirty racks
/// costs the same as one rack, and it doesn't matter in what order the
/// simulation lists them.
const KINDS: [Hum; 15] = [
    Hum::Fan,
    Hum::Transformer,
    Hum::Servers,
    Hum::Neon,
    Hum::Water,
    Hum::Steam,
    Hum::Fire,
    Hum::Radio(0),
    Hum::Radio(1),
    Hum::Radio(2),
    Hum::Radio(3),
    Hum::Crackle,
    Hum::Alarm,
    Hum::Bell,
    Hum::Shower,
];

/// Volume of one machine kind at each ear.
#[derive(Clone, Copy, Default)]
struct HumBus {
    /// The share heard at full brightness, for left and right.
    clear: [Glide; 2],
    /// The low-passed share, for machines behind walls or far away.
    dull: [Glide; 2],
    /// The low-pass for the dull share.
    filter: OnePole,
}

/// Every continuous sound, with its playheads, volumes and timers.
pub struct Beds {
    dice: Dice,
    rain: [Wander; 2],
    traffic: Looper,
    vent: Drift,
    fan: Drift,
    servers: Drift,
    water: Drift,
    steam: Drift,
    fire: Drift,
    /// Frames that the radio stations have been on the air. They do not wait for listeners.
    air: f64,
    crackle: stations::Crackle,
    alarm: Looper,
    bell: Looper,
    shower: Drift,
    /// The hum of coils, once for transformers and once for lamps, and the
    /// sizzle of old lamps.
    mains: Looper,
    tubes: Looper,
    sizzle: Looper,

    // Volumes for each layer. "roof" is rain heard from inside.
    rain_open: Glide,
    rain_roof: Glide,
    wind: Glide,
    city: Glide,
    city_wall: Glide,
    vents: Glide,
    rumble: Glide,

    // Filters that shape each layer, one per ear where the layer is stereo.
    roof_filter: [OnePole; 2],
    wind_filter: [Svf; 2],
    city_filter: [OnePole; 2],
    vent_filter: OnePole,
    rumble_filter: [OnePole; 2],

    /// Slow random drift, 0..1, that makes wind and rain swell and fade.
    gust: f32,
    /// The strength the gust is drifting towards.
    gust_goal: f32,
    /// Seconds until the gust picks a new strength, and until each rare event.
    gust_wait: f32,
    /// Thunderclaps played or skipped so far.
    claps: Option<i32>,
    speech_wait: f32,
    train_wait: f32,
    drip_wait: f32,
    /// Seconds into the present train, if one is passing.
    train_time: Option<f32>,
    /// A falling water drop: seconds since impact, pitch in Hz, side -1..1. Then the
    /// position in its wave, 0..1.
    drip: (f32, f32, f32),
    drip_phase: f32,

    hums: [HumBus; KINDS.len()],
}

/// Seconds an undercity train takes to pass.
const TRAIN: f32 = 13.;

impl Default for Beds {
    fn default() -> Self {
        Self {
            dice: Dice::new(0x5ea51de),
            rain: [Wander::new("loop_rain", 0.), Wander::new("loop_rain", 0.47)],
            traffic: Looper::new("loop_traffic", 0.3),
            vent: Drift::new("loop_fan", 1),
            fan: Drift::new("loop_fan", 2),
            servers: Drift::new("loop_servers", 3),
            water: Drift::new("loop_water", 4),
            steam: Drift::new("loop_steam", 5),
            fire: Drift::new("loop_fire", 6),
            air: 0.,
            crackle: stations::Crackle::default(),
            alarm: Looper::new("alarm", 0.),
            bell: Looper::new("loop_bell", 0.),
            shower: Drift::new("loop_shower", 7),
            mains: Looper::new("loop_mains", 0.),
            tubes: Looper::new("loop_tubes", 0.4),
            sizzle: Looper::new("loop_sizzle", 0.),
            rain_open: Glide::default(),
            rain_roof: Glide::default(),
            wind: Glide::default(),
            city: Glide::default(),
            city_wall: Glide::default(),
            vents: Glide::default(),
            rumble: Glide::default(),
            roof_filter: Default::default(),
            wind_filter: Default::default(),
            city_filter: Default::default(),
            vent_filter: OnePole::default(),
            rumble_filter: Default::default(),
            gust: 0.5,
            gust_goal: 0.6,
            gust_wait: 2.,
            claps: None,
            speech_wait: 20.,
            train_wait: 25.,
            drip_wait: 1.,
            train_time: None,
            drip: (9., 900., 0.),
            drip_phase: 0.,
            hums: Default::default(),
        }
    }
}

/// Count down by `dt` and report the moment it reaches zero, then start again
/// from a random wait between `low` and `high` seconds.
fn due(wait: &mut f32, dt: f32, dice: &mut Dice, low: f32, high: f32) -> bool {
    *wait -= dt;
    let now = *wait <= 0.;
    if now {
        *wait = dice.range(low, high);
    }
    now
}

impl Beds {
    /// Other gusts, and other moments for trains and announcements, see `Mixer::shuffle`.
    pub fn shuffle(&mut self, dice: Dice) {
        self.dice = dice;
        self.speech_wait = self.dice.range(12., 45.);
        self.train_wait = self.dice.range(10., 45.);
    }
    /// Advance the rare events. Thunder and announcements are full recordings,
    /// so they are handed back for the mixer to play as ordinary voices.
    pub fn events(&mut self, scene: &Ambience, frames: usize) -> Option<(Shot, f32)> {
        let dt = frames as f32 / RATE;
        let outdoors = (1. - scene.indoors) * (1. - scene.underground);
        if due(&mut self.gust_wait, dt, &mut self.dice, 1.5, 5.) {
            self.gust_goal = self.dice.range(0.1, 1.);
        }
        self.gust += (self.gust_goal - self.gust) * (dt * 0.7).min(1.);
        if due(&mut self.train_wait, dt, &mut self.dice, 35., 80.) {
            self.train_time = Some(0.);
        }
        if due(&mut self.drip_wait, dt, &mut self.dice, 0.25, 1.9) {
            self.drip = (0., self.dice.range(620., 1500.), self.dice.range(-1., 1.));
        }
        let bed = |family, gain, muffle| {
            Some((
                Shot {
                    family,
                    gain,
                    reach: 1.,
                    send: 0.5,
                    pitch: 1.,
                    vary: 0.06,
                    variant: None,
                    late: 0.,
                },
                muffle,
            ))
        };
        // Thunder keeps to the lightning (storm.rs). Whatever was heard before the
        // first call or a loaded game is over.
        let (count, near) = scene.claps;
        let last = self.claps.replace(count).unwrap_or(count);
        if count == last + 1 && scene.underground < 0.5 {
            let near = 0.35 + 0.65 * near;
            return bed("thunder", 0.75 * near, 0.55 * (1. - outdoors));
        }
        // The building only talks where there are speakers, and only with power.
        // It stays quiet in a fight, where it would mask guards calling out.
        if due(&mut self.speech_wait, dt, &mut self.dice, 50., 130.)
            && scene.indoors > 0.5
            && scene.power > 0.5
            && scene.tension < 0.7
        {
            let mut announcement = bed("pa", 0.2, 0.32)?;
            announcement.0.send = 1.4;
            announcement.0.vary = 0.;
            return Some(announcement);
        }
        None
    }

    /// Add every layer to `out`, and the parts that should echo to `echo`.
    /// `pace` slows the recordings while Overclock runs.
    pub fn mix(
        &mut self,
        out: &mut [[f32; 2]],
        echo: &mut [[f32; 2]],
        scene: &Ambience,
        pace: f32,
    ) {
        let frames = out.len();
        debug_assert!(frames <= BLOCK);
        let inside = scene.indoors.clamp(0., 1.);
        let below = scene.underground.clamp(0., 1.);
        let open = (1. - inside) * (1. - below);
        let high = smoothstep(4., 55., scene.height);
        let gust = self.gust;

        // Decide where each layer is heading.
        self.rain_open
            .aim(0.2 * open * (0.75 + 0.25 * gust), 0.25, frames);
        self.rain_roof
            .aim(0.3 * inside * (1. - below), 0.25, frames);
        self.wind.aim(
            open * (0.05 + 0.75 * high) * (0.25 + 0.75 * gust * gust),
            0.6,
            frames,
        );
        self.city.aim(0.2 * open * (1. - 0.45 * high), 0.4, frames);
        self.city_wall.aim(0.1 * inside * (1. - below), 0.4, frames);
        self.vents
            .aim(0.34 * inside * scene.power.clamp(0., 1.), 0.8, frames);
        let train = self.train_time.map_or(0., |t| {
            let swell = (std::f32::consts::PI * t / TRAIN).sin();
            swell * swell
        });
        self.rumble.aim(below * (0.55 + 1.1 * train), 0.4, frames);

        let dt = frames as f32 / RATE;
        self.train_time = self.train_time.map(|t| t + dt).filter(|&t| t < TRAIN);

        // Filters for this block. A gust is brighter as well as louder.
        let roof = cutoff(420.);
        // Traffic keeps more treble the less wall there is in the way.
        let bare = self.city.value() / (self.city.value() + self.city_wall.value() + 1e-6);
        let street = cutoff(190. + (1310. - 900. * high) * bare);
        let vent = cutoff(280.);
        let deep = cutoff(75. + 45. * train);
        let breeze = [
            Tune::new(210. + 330. * gust, 1.5),
            Tune::new(250. + 380. * gust, 1.7),
        ];
        // The air of every storey comes from a plant of its own.
        self.vent.stands(V(0., (scene.ear.1 / 5.).floor() * 5., 0.), frames);
        let drip_on = below > 0.01 && self.drip.0 < 0.3;

        for (frame, echo) in out.iter_mut().zip(echo.iter_mut()) {
            let (a, b) = (self.dice.noise(), self.dice.noise());
            // Rain. Slightly different speeds keep the two ears unrelated, which
            // makes it surround the head instead of sitting in the middle.
            let rain = [
                self.rain[0].next(0.97 * pace, &mut self.dice),
                self.rain[1].next(1.05 * pace, &mut self.dice),
            ];
            let (rain_open, rain_roof) = (self.rain_open.next(), self.rain_roof.next());
            let wind_level = self.wind.next();
            let (city, city_wall) = (self.city.next(), self.city_wall.next());
            let traffic = self.traffic.next(0.9 * pace);
            let rumble_level = self.rumble.next();
            let vents = self.vent_filter.low(self.vent.next(0.62 * pace), vent) * self.vents.next();

            let drip = if drip_on {
                // A drop rings because it traps a bubble, whose pitch climbs as
                // it shrinks. That upward chirp is what says "water".
                let (t, pitch, _) = self.drip;
                self.drip.0 += 1. / RATE;
                self.drip_phase = (self.drip_phase + pitch * (1. + 5. * t) / RATE).fract();
                (TAU * self.drip_phase).sin() * (-t * 38.).exp() * (t * 900.).min(1.) * 0.07 * below
            } else {
                0.
            };
            let drop_side = self.drip.2;

            for (i, noise) in [a, b].into_iter().enumerate() {
                let roofed = self.roof_filter[i].low(rain[i], roof);
                let gale = self.wind_filter[i].run(noise, &breeze[i]).1;
                let road = self.city_filter[i].low(traffic + noise * 0.05, street);
                let quake = self.rumble_filter[i].low(noise, deep) * rumble_level;
                let lean = 1. + drop_side * [-0.8, 0.8][i];
                frame[i] += rain[i] * rain_open
                    + roofed * rain_roof
                    + gale * wind_level * 0.5
                    + road * (city + city_wall)
                    + quake
                    + vents
                    + drip * lean * 0.35;
                echo[i] += drip * lean + quake * 0.1;
            }
        }
        self.machines(out, echo, scene, pace);
    }

    /// Fans, transformers and the rest: see [`KINDS`].
    fn machines(
        &mut self,
        out: &mut [[f32; 2]],
        echo: &mut [[f32; 2]],
        scene: &Ambience,
        pace: f32,
    ) {
        let frames = out.len();
        let listener = Listener {
            ear: scene.ear,
            yaw: scene.yaw,
        };
        self.air += frames as f64 * pace as f64;
        for (kind, bus) in KINDS.iter().zip(&mut self.hums) {
            // Add up what every machine of this kind contributes at each ear.
            let mut clear = [0f32; 2];
            let mut dull = [0f32; 2];
            let mut best = (0f32, V(0., 0., 0.));
            for &(at, hum, gain, muffle) in &scene.hums {
                if hum != *kind {
                    continue;
                }
                let place = Placement {
                    at: Some(at),
                    gain,
                    reach: 2.6,
                    send: 0.,
                    muffle: muffle.clamp(0., 1.),
                };
                let heard = hear(&place, &listener);
                if heard.gain[0] + heard.gain[1] > best.0 {
                    best = (heard.gain[0] + heard.gain[1], at);
                }
                for i in 0..2 {
                    // 1 when bright, 0 when most of the treble has been lost.
                    let bright = smoothstep(500., 9000., heard.tone[i]);
                    clear[i] += heard.gain[i] * bright;
                    dull[i] += heard.gain[i] * (1. - bright);
                }
            }
            for i in 0..2 {
                // Many machines together level off instead of growing forever.
                bus.clear[i].aim(clear[i] / (1. + 0.35 * clear[i]), 0.08, frames);
                bus.dull[i].aim(dull[i] / (1. + 0.35 * dull[i]), 0.08, frames);
            }
            if bus.clear.iter().chain(&bus.dull).all(Glide::silent) {
                continue;
            }
            // The one that is heard best says what this place sounds like (drift.rs).
            match kind {
                Hum::Fan => self.fan.stands(best.1, frames),
                Hum::Servers => self.servers.stands(best.1, frames),
                Hum::Water => self.water.stands(best.1, frames),
                Hum::Steam => self.steam.stands(best.1, frames),
                Hum::Fire => self.fire.stands(best.1, frames),
                Hum::Shower => self.shower.stands(best.1, frames),
                _ => {}
            }
            let tone = cutoff(420.);
            let program = if let Hum::Radio(k) = kind { stations::clip(*k) } else { None };
            for (n, (frame, echo)) in out.iter_mut().zip(echo.iter_mut()).enumerate() {
                let sound = match kind {
                    Hum::Fan => self.fan.next(pace) * 0.55,
                    Hum::Transformer => self.mains.next(pace) * 0.5,
                    Hum::Servers => self.servers.next(pace) * 0.55,
                    Hum::Neon => self.tubes.next(pace) * 0.6 + self.sizzle.next(pace) * 0.1,
                    Hum::Water => self.water.next(pace) * 0.6,
                    Hum::Steam => self.steam.next(pace) * 0.6,
                    Hum::Fire => self.fire.next(pace) * 0.7,
                    Hum::Radio(k) => match &program {
                        // The stations did not all begin at the same moment.
                        Some(clip) => stations::sample(clip, self.air + n as f64 * pace as f64 + *k as f64 * 700_000.) * 0.5,
                        None => self.crackle.next(&mut self.dice) * 0.5,
                    },
                    Hum::Crackle => self.crackle.next(&mut self.dice),
                    Hum::Alarm => self.alarm.next(pace) * 0.5,
                    Hum::Bell => self.bell.next(pace) * 0.6,
                    Hum::Shower => self.shower.next(pace) * 0.7,
                };
                let soft = bus.filter.low(sound, tone);
                for i in 0..2 {
                    let heard = sound * bus.clear[i].next() + soft * bus.dull[i].next();
                    frame[i] += heard;
                    echo[i] += heard * 0.3;
                }
            }
        }
    }
}

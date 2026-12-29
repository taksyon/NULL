//! Continuous sound of the surroundings: weather, city, building and machines.
//!
//! Recorded loops give natural detail, and filtered noise fills in underneath.
//! Noise never repeats, so it hides the moment a loop comes round again. Each
//! layer has a volume that follows [`Ambience`], and most have two versions: the
//! full sound, and a low-passed one for when there is a wall or roof in between.
//! Walking indoors slides from the first to the second, so rain drops from a hiss
//! overhead to a dull drumming.
use super::bank::{bank, Clip};
use super::cues::Shot;
use super::dsp::{cutoff, smoothstep, Dice, Glide, OnePole, Svf, Tune, BLOCK, RATE};
use super::voice::{hear, Placement};
use super::{Ambience, Hum, Listener};
use std::f32::consts::TAU;

/// A playhead going round a looped recording.
struct Looper {
    clip: Clip,
    position: f32,
}

impl Looper {
    /// `phase` 0..1 is where to begin. Two loopers on one clip with different
    /// starts and speeds sound like two separate recordings.
    fn new(name: &str, phase: f32) -> Self {
        let clip = bank().clip(name);
        Self {
            position: clip.data.len() as f32 * phase,
            clip,
        }
    }
    /// Move on and read one sample. `speed` 1 is normal pitch.
    #[inline]
    fn next(&mut self, speed: f32) -> f32 {
        let length = self.clip.data.len() as f32 - 1.;
        self.position += speed * self.clip.speed;
        if self.position >= length {
            self.position -= length;
        }
        self.clip.read(self.position)
    }
}

/// The kinds of machine. Every machine of a kind shares one sound source,
/// played at the combined volume of all of them. A server hall with thirty racks
/// costs the same as one rack, and it doesn't matter in what order the
/// simulation lists them.
const KINDS: [Hum; 11] = [
    Hum::Fan,
    Hum::Transformer,
    Hum::Servers,
    Hum::Neon,
    Hum::Water,
    Hum::Steam,
    Hum::Fire,
    Hum::Tape,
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
    rain: [Looper; 2],
    traffic: Looper,
    vent: Looper,
    fan: Looper,
    servers: Looper,
    water: Looper,
    steam: Looper,
    fire: Looper,
    tape: Looper,
    alarm: Looper,
    bell: Looper,
    shower: Looper,
    /// One cycle of mains hum. Playing it round and round is far cheaper than
    /// adding up sine waves for every sample.
    mains: Vec<f32>,
    /// Playhead in that cycle, in samples.
    mains_at: f32,

    // Volumes for each layer. "roof" is rain heard from inside.
    rain_open: Glide,
    rain_roof: Glide,
    wind: Glide,
    city: Glide,
    city_wall: Glide,
    vents: Glide,
    rumble: Glide,
    siren: Glide,

    // Filters that shape each layer, one per ear where the layer is stereo.
    roof_filter: [OnePole; 2],
    wind_filter: [Svf; 2],
    city_filter: [OnePole; 2],
    vent_filter: OnePole,
    rumble_filter: [OnePole; 2],
    siren_filter: OnePole,

    /// Slow random drift, 0..1, that makes wind and rain swell and fade.
    gust: f32,
    /// The strength the gust is drifting towards.
    gust_goal: f32,
    /// Seconds until the gust picks a new strength, and until each rare event.
    gust_wait: f32,
    /// Thunderclaps played or skipped so far.
    claps: Option<i32>,
    siren_wait: f32,
    speech_wait: f32,
    train_wait: f32,
    drip_wait: f32,
    /// Seconds into the present siren or train, if one is passing.
    siren_time: Option<f32>,
    /// Position in the siren's wave, 0..1. `drip_phase` is the same for a drop.
    siren_phase: f32,
    train_time: Option<f32>,
    /// A falling water drop: seconds since impact, pitch in Hz, side -1..1.
    drip: (f32, f32, f32),
    drip_phase: f32,

    hums: [HumBus; KINDS.len()],
}

/// Seconds a distant siren takes to pass, and an undercity train.
const SIREN: f32 = 21.;
const TRAIN: f32 = 13.;

impl Default for Beds {
    fn default() -> Self {
        // 100 Hz fits exactly 441 samples. Real transformers hum at twice the
        // mains frequency, with a few overtones from the vibrating core.
        let mains = (0..441)
            .map(|i| {
                let t = TAU * i as f32 / 441.;
                [(1., 0.6), (2., 0.3), (3., 0.22), (6., 0.08), (9., 0.05)]
                    .iter()
                    .map(|(k, a)| (t * k + k).sin() * a)
                    .sum()
            })
            .collect();
        Self {
            dice: Dice::new(0x5ea51de),
            rain: [Looper::new("loop_rain", 0.), Looper::new("loop_rain", 0.47)],
            traffic: Looper::new("loop_traffic", 0.3),
            vent: Looper::new("loop_fan", 0.5),
            fan: Looper::new("loop_fan", 0.),
            servers: Looper::new("loop_servers", 0.),
            water: Looper::new("loop_water", 0.),
            steam: Looper::new("loop_steam", 0.),
            fire: Looper::new("loop_fire", 0.),
            tape: Looper::new("loop_tape", 0.),
            alarm: Looper::new("alarm", 0.),
            bell: Looper::new("loop_bell", 0.),
            shower: Looper::new("loop_shower", 0.),
            mains,
            mains_at: 0.,
            rain_open: Glide::default(),
            rain_roof: Glide::default(),
            wind: Glide::default(),
            city: Glide::default(),
            city_wall: Glide::default(),
            vents: Glide::default(),
            rumble: Glide::default(),
            siren: Glide::default(),
            roof_filter: Default::default(),
            wind_filter: Default::default(),
            city_filter: Default::default(),
            vent_filter: OnePole::default(),
            rumble_filter: Default::default(),
            siren_filter: OnePole::default(),
            gust: 0.5,
            gust_goal: 0.6,
            gust_wait: 2.,
            claps: None,
            siren_wait: 33.,
            speech_wait: 20.,
            train_wait: 25.,
            drip_wait: 1.,
            siren_time: None,
            siren_phase: 0.,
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
    /// Advance the rare events. Thunder and announcements are full recordings,
    /// so they are handed back for the mixer to play as ordinary voices.
    pub fn events(&mut self, scene: &Ambience, frames: usize) -> Option<(Shot, f32)> {
        let dt = frames as f32 / RATE;
        let outdoors = (1. - scene.indoors) * (1. - scene.underground);
        if due(&mut self.gust_wait, dt, &mut self.dice, 1.5, 5.) {
            self.gust_goal = self.dice.range(0.1, 1.);
        }
        self.gust += (self.gust_goal - self.gust) * (dt * 0.7).min(1.);
        if due(&mut self.siren_wait, dt, &mut self.dice, 45., 110.) {
            self.siren_time = Some(0.);
        }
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
        let siren_level = self.siren_time.map_or(0., |t| {
            let swell = (std::f32::consts::PI * t / SIREN).sin();
            swell * swell
        });
        self.siren
            .aim(0.035 * siren_level * open.max(0.12), 0.3, frames);
        for (time, end) in [(&mut self.siren_time, SIREN), (&mut self.train_time, TRAIN)] {
            *time = time.map(|t| t + dt).filter(|&t| t < end);
        }
        // The wail itself, falling slightly in pitch as it drives away.
        let wail = self.siren_time.map_or(0., |t| {
            (640. + 210. * (TAU * t / 4.4).sin()) * (1.03 - 0.06 * t / SIREN)
        });

        // Filters for this block. A gust is brighter as well as louder.
        let roof = cutoff(420.);
        // Traffic keeps more treble the less wall there is in the way.
        let bare = self.city.value() / (self.city.value() + self.city_wall.value() + 1e-6);
        let street = cutoff(190. + (1310. - 900. * high) * bare);
        let vent = cutoff(280.);
        let deep = cutoff(75. + 45. * train);
        let siren_tone = cutoff(800.);
        let breeze = [
            Tune::new(210. + 330. * gust, 1.5),
            Tune::new(250. + 380. * gust, 1.7),
        ];
        let drip_on = below > 0.01 && self.drip.0 < 0.3;

        for (frame, echo) in out.iter_mut().zip(echo.iter_mut()) {
            let (a, b) = (self.dice.noise(), self.dice.noise());
            // Rain. Slightly different speeds keep the two ears unrelated, which
            // makes it surround the head instead of sitting in the middle.
            let rain = [
                self.rain[0].next(0.97 * pace),
                self.rain[1].next(1.05 * pace),
            ];
            let (rain_open, rain_roof) = (self.rain_open.next(), self.rain_roof.next());
            let wind_level = self.wind.next();
            let (city, city_wall) = (self.city.next(), self.city_wall.next());
            let traffic = self.traffic.next(0.9 * pace);
            let rumble_level = self.rumble.next();
            let vents = self.vent_filter.low(self.vent.next(0.62 * pace), vent) * self.vents.next();

            self.siren_phase = (self.siren_phase + wail * pace / RATE).fract();
            // A triangle wave: soft enough for something kilometres away.
            let siren = self
                .siren_filter
                .low(4. * (self.siren_phase - 0.5).abs() - 1., siren_tone)
                * self.siren.next();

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
                    + drip * lean * 0.35
                    + siren;
                echo[i] += drip * lean + siren * 0.8 + quake * 0.1;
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
        // The mains hum for this block, shared by every kind that uses it.
        let mut mains = [0f32; BLOCK];
        for value in &mut mains[..frames] {
            self.mains_at = (self.mains_at + pace) % self.mains.len() as f32;
            *value = self.mains[self.mains_at as usize];
        }
        for (kind, bus) in KINDS.iter().zip(&mut self.hums) {
            // Add up what every machine of this kind contributes at each ear.
            let mut clear = [0f32; 2];
            let mut dull = [0f32; 2];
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
            let tone = cutoff(420.);
            for ((frame, echo), &mains) in out.iter_mut().zip(echo.iter_mut()).zip(&mains) {
                let sound = match kind {
                    Hum::Fan => self.fan.next(pace) * 0.55,
                    Hum::Transformer => mains * 0.3,
                    Hum::Servers => self.servers.next(pace) * 0.55 + mains * 0.03,
                    Hum::Neon => {
                        // Gas tubes strike on every mains half-cycle. Squaring the
                        // hum sharpens it into that dry buzz.
                        let buzz = mains * mains * mains.signum();
                        buzz * 0.4 + self.dice.noise() * buzz.abs() * 0.12
                    }
                    Hum::Water => self.water.next(pace) * 0.6,
                    Hum::Steam => self.steam.next(pace) * 0.6,
                    Hum::Fire => self.fire.next(pace) * 0.7,
                    Hum::Tape => self.tape.next(pace) * 0.5,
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

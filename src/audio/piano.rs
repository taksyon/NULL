//! The grand piano, as an instrument that is played.
//!
//! grand.rs has the recordings: every fourth key, struck softly, firmly and strongly. A key in
//! between is its neighbour, played a little faster or slower. What a recording of a single note
//! cannot know is added here: the damper that falls on the string when the key is
//! let go, and the pedal that lifts all dampers, so that every other string begins to hum along.
use super::dsp::{cutoff, Glide, OnePole, BLOCK, RATE};
use super::grand::{notes, wake, Note, HEADROOM};
use super::voice::{hear, Placement};
use super::{Listener, V};

/// What a hand or a foot does to the instrument.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Touch {
    /// A key goes down (60 is the C in the middle), 0 as softly as possible to 1 with full force.
    Down(u8, f32),
    Up(u8),
    /// The right pedal.
    Pedal(bool),
    /// Whoever played has gone: every key up, pedal up.
    Off,
}

/// Strings sounding at the same time. Then the quietest is dampened, which nobody notices.
const STRINGS: usize = 40;
/// The highest strings are so short that no piano has dampers for them.
const UNDAMPED: u8 = 90;
/// How loud the whole instrument is.
const VOLUME: f32 = 0.95;

struct Tone {
    note: &'static Note,
    key: u8,
    position: f64,
    speed: f64,
    /// Volume, and what is left of it since the damper touches the string.
    gain: f32,
    left: f32,
    /// Its part per block while the damper rests on it, `None` while the string is free.
    damped: Option<f32>,
}

/// The strings that hum along: twelve, one for each note of the lowest octave but one. Every string
/// also answers to all multiples of its pitch, so these twelve speak for the rest.
struct Hum {
    line: [f32; 2048],
    delay: f32,
    dull: OnePole,
}

/// The low-pass in such a string holds everything back by so many samples.
const LAG: f32 = 3.7;

pub struct Piano {
    tones: Vec<Tone>,
    pedal: bool,
    /// Keys that are held.
    held: [bool; 128],
    hums: Vec<Hum>,
    write: usize,
    /// How freely the strings hum, 0..1, and what they still have in them.
    open: Glide,
    ringing: f32,
    /// How loud the strings were together lately, and how far that is turned down ([`calm`]).
    crowd: f32,
    calm: Glide,
    /// Volume per ear, how wide it sounds, and the wall in between.
    gain: [Glide; 2],
    width: Glide,
    filter: [OnePole; 2],
    pub place: V,
    pub muffle: f32,
}

impl Default for Piano {
    fn default() -> Self {
        let hums = (36..48).map(|key| Hum { line: [0.; 2048], delay: RATE / (440. * 2f32.powf((key as f32 - 69.) / 12.)) - LAG, dull: OnePole::default() });
        Self {
            tones: Vec::with_capacity(STRINGS + 16),
            pedal: false,
            held: [false; 128],
            hums: hums.collect(),
            write: 0,
            open: Glide::default(),
            ringing: 0.,
            crowd: 0.,
            calm: Glide::at(1.),
            gain: Default::default(),
            width: Glide::default(),
            filter: Default::default(),
            place: V(0., 0., 0.),
            muffle: 0.,
        }
    }
}

/// One string should be well heard, ten at full force must not distort. So a crowd is turned down
/// softly, as an engineer beside the instrument would.
fn calm(peak: f32) -> f32 {
    const FREE: f32 = 0.35;
    if peak < FREE { 1. } else { (FREE + (peak - FREE) * 0.4) / peak }
}

/// How fast a damper silences a string, as its part per block. Long bass strings take longer.
fn felt(key: u8) -> f32 {
    let seconds = 0.045 + 0.13 * (1. - (key as f32 - 21.) / 70.).clamp(0., 1.).powi(2);
    (-(BLOCK as f32) / RATE / seconds).exp()
}

/// The same for a string that is struck again or has to make room.
const HUSH: f32 = 0.86;

impl Piano {
    pub fn touch(&mut self, touch: Touch) {
        match touch {
            Touch::Down(key, force) => self.strike(key.clamp(21, 108), force.clamp(0., 1.)),
            Touch::Up(key) => {
                self.held[key as usize & 127] = false;
                self.dampen();
            }
            Touch::Pedal(down) => {
                self.pedal = down;
                self.dampen();
            }
            Touch::Off => {
                self.pedal = false;
                self.held = [false; 128];
                self.dampen();
            }
        }
    }

    /// The dampers fall on every string that is neither held nor freed by the pedal.
    fn dampen(&mut self) {
        for t in &mut self.tones {
            if !self.pedal && !self.held[t.key as usize] && t.key < UNDAMPED && t.damped.is_none() {
                t.damped = Some(felt(t.key));
            }
        }
    }

    fn strike(&mut self, key: u8, force: f32) {
        self.held[key as usize] = true;
        for t in self.tones.iter_mut().filter(|t| t.key == key) {
            t.damped = Some(HUSH);
        }
        let touch = if force < 0.45 { 0 } else if force < 0.78 { 1 } else { 2 };
        let far = |n: &Note| (n.key as i32 - key as i32).abs();
        // While the recordings are being unpacked the instrument is mute.
        let Some(note) = notes().iter().filter(|n| n.touch == touch).min_by_key(|n| far(n)) else {
            return;
        };
        if self.tones.iter().filter(|t| t.damped.is_none()).count() >= STRINGS {
            let quiet = |t: &Tone| t.gain * t.loudness();
            if let Some(t) = self.tones.iter_mut().filter(|t| t.damped.is_none()).min_by(|a, b| quiet(a).total_cmp(&quiet(b))) {
                t.damped = Some(HUSH);
            }
        }
        if self.tones.len() == self.tones.capacity() {
            return;
        }
        self.tones.push(Tone {
            note,
            key,
            position: 0.,
            speed: note.tune as f64 * 2f64.powf((key as f64 - note.key as f64) / 12.),
            // 20 decibels between a whisper and full force.
            gain: 10f32.powf(-20. * (1. - force) / 20.) / HEADROOM,
            left: 1.,
            damped: None,
        });
    }

    /// Strings sounding now, for the tests.
    #[cfg(test)]
    pub fn sounding(&self) -> usize {
        self.tones.len()
    }

    /// Add the instrument to the world and to what the walls throw back. `near` says that somebody
    /// could soon be sitting at it.
    pub fn mix(&mut self, out: &mut [[f32; 2]], echo: &mut [[f32; 2]], listener: &Listener, near: bool) {
        if near {
            wake();
        }
        if self.tones.is_empty() && self.ringing < 1e-5 {
            return;
        }
        let frames = out.len();
        let mut bus = [[0f32; 2]; BLOCK];
        let bus = &mut bus[..frames];
        self.tones.retain_mut(|t| t.mix(bus));
        self.hum(bus);
        let peak = bus.iter().flatten().fold(0f32, |a, x| a.max(x.abs()));
        self.crowd = peak.max(self.crowd * 0.997);
        self.calm.aim(calm(self.crowd), if peak >= self.crowd { 0.002 } else { 0.05 }, frames);
        let heard = hear(&Placement { at: Some(self.place), gain: 1., reach: 5., send: 0., muffle: self.muffle }, listener);
        // At the keyboard it surrounds the player, the bass on the left. Across the room it is one
        // thing in one place.
        let far = (self.place - listener.ear).len();
        let width = 1. - ((far - 2.) / 5.).clamp(0., 1.);
        let fresh = self.gain.iter().all(|g| g.value() == 0.);
        self.width.aim(width, 0.1, frames);
        if fresh {
            self.width = Glide::at(width);
        }
        for i in 0..2 {
            let gain = heard.gain[i] * VOLUME;
            if fresh {
                self.gain[i] = Glide::at(gain);
            }
            self.gain[i].aim(gain, 0.05, frames);
        }
        let tone = heard.tone.map(cutoff);
        for ((x, out), echo) in bus.iter().zip(out).zip(echo) {
            let width = self.width.next();
            let middle = (x[0] + x[1]) * 0.5;
            let calm = self.calm.next();
            for i in 0..2 {
                let y = self.filter[i].low(middle + (x[i] - middle) * width, tone[i]) * self.gain[i].next() * calm;
                out[i] += y;
                // The echo of a room is about equally loud everywhere in it.
                echo[i] += y * (0.3 + 0.35 * (1. - width));
            }
        }
    }

    /// The strings that were not struck. With the pedal up their dampers keep them still.
    fn hum(&mut self, bus: &mut [[f32; 2]]) {
        let frames = bus.len();
        self.open.aim(self.pedal as i32 as f32, 0.06, frames);
        let mut most = 0f32;
        let dull = cutoff(1900.);
        for x in bus.iter_mut() {
            let open = self.open.next();
            let push = (x[0] + x[1]) * 0.05 * open;
            // Free strings lose about a third per second. Dampers stop them within a few swings.
            let keep = 0.86 + 0.134 * open;
            let mut sum = [0f32; 2];
            for (i, hum) in self.hums.iter_mut().enumerate() {
                let back = self.write as f32 + 2048. - hum.delay;
                let (k, part) = (back as usize, back.fract());
                let (a, b) = (hum.line[k & 2047], hum.line[(k + 1) & 2047]);
                let y = hum.dull.low(a + (b - a) * part, dull) * keep;
                hum.line[self.write] = push + y + 1e-18;
                sum[i % 2] += y;
            }
            self.write = (self.write + 1) & 2047;
            most = most.max(sum[0].abs()).max(sum[1].abs());
            x[0] += (sum[0] + 0.4 * sum[1]) * 0.5;
            x[1] += (sum[1] + 0.4 * sum[0]) * 0.5;
        }
        self.ringing = most.max(self.ringing * 0.9);
    }
}

impl Tone {
    /// Roughly how loud the string is at this moment.
    fn loudness(&self) -> f32 {
        let at = self.position as usize;
        let part = self.note.data.get(at..at + 256).unwrap_or(&[]);
        self.left * part.iter().map(|x| (x[0] as i32).abs() + (x[1] as i32).abs()).sum::<i32>() as f32
    }

    /// Returns false once nothing is left to hear.
    fn mix(&mut self, bus: &mut [[f32; 2]]) -> bool {
        let next = self.left * self.damped.unwrap_or(1.);
        let step = (next - self.left) / bus.len() as f32;
        for x in bus {
            let k = self.position as usize;
            let t = (self.position - k as f64) as f32;
            let Some(&[p, a, b, n]) = self.note.data.get(k..k + 4) else {
                return false;
            };
            self.left += step;
            let gain = self.gain * self.left / 32768.;
            // A smooth curve through four samples. Straight lines between two would make the
            // treble dull and hiss.
            for i in 0..2 {
                let [p, a, b, n] = [p[i], a[i], b[i], n[i]].map(|x| x as f32);
                let c = 0.5 * (b - p);
                let d = p - 2.5 * a + 2. * b - 0.5 * n;
                let e = 0.5 * (n - p) + 1.5 * (a - b);
                x[i] += (((e * t + d) * t + c) * t + a) * gain;
            }
            self.position += self.speed;
        }
        self.left > 2e-4
    }
}

#[cfg(test)]
mod tests {
    use super::super::{grand, tests::write_wav, Ambience, Cue, Mixer};
    use super::*;

    const AT: V = V(0., -0.4, -0.7);

    /// A pianist in a room.
    struct Stage {
        mixer: Mixer,
        /// The same room without a pianist. What it sounds like is subtracted.
        empty: Mixer,
        scene: Ambience,
        out: Vec<f32>,
    }
    impl Stage {
        fn new() -> Self {
            grand::ready();
            let scene = Ambience { indoors: 1., room: 0.4, piano: Some(true), ..Default::default() };
            Self { mixer: Mixer::default(), empty: Mixer::default(), scene, out: Vec::new() }
        }
        fn play(&mut self, touch: Touch) {
            self.mixer.play(Cue::Piano(AT, touch), &Listener::default(), 0.);
        }
        /// Let so many seconds pass and return them.
        fn hear(&mut self, seconds: f32) -> Vec<f32> {
            let mut part = vec![0.; (seconds * RATE) as usize * 2];
            self.mixer.mix(&mut part, 1., 0., &self.scene);
            self.out.extend(&part);
            let mut without = vec![0.; part.len()];
            self.empty.mix(&mut without, 1., 0., &self.scene);
            part.iter().zip(without).map(|(a, b)| a - b).collect()
        }
        /// (when, key, how long, how hard)
        fn perform(&mut self, piece: &[(f32, u8, f32, f32)], pedal: &[f32], end: f32) {
            let mut events: Vec<(f32, Touch)> = Vec::new();
            for &(at, key, long, force) in piece {
                events.push((at, Touch::Down(key, force)));
                events.push((at + long, Touch::Up(key)));
            }
            for &at in pedal {
                events.push((at, Touch::Pedal(false)));
                events.push((at + 0.07, Touch::Pedal(true)));
            }
            events.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut now = 0.;
            for (at, touch) in events {
                if at > now {
                    self.hear(at - now);
                    now = at;
                }
                self.play(touch);
            }
            self.play(Touch::Off);
            self.hear(end);
        }
    }
    fn loud(x: &[f32]) -> f32 {
        10. * (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32 + 1e-12).log10()
    }
    /// A click has power at every pitch, also where a piano has none: how much the third
    /// difference jumps at most.
    fn click(x: &[f32]) -> f32 {
        let left: Vec<f32> = x.iter().step_by(2).copied().collect();
        left.windows(4).map(|w| (w[3] - 3. * w[2] + 3. * w[1] - w[0]).abs()).fold(0., f32::max)
    }

    #[test]
    fn a_key_sounds_at_once_and_ends_when_it_is_let_go() {
        for key in [21, 33, 48, 60, 71, 85] {
            let mut s = Stage::new();
            s.hear(0.3);
            s.play(Touch::Down(key, 0.6));
            assert!(loud(&s.hear(0.012)) > -45., "{key} is late");
            let held = loud(&s.hear(0.5));
            s.play(Touch::Up(key));
            s.hear(0.5);
            let after = loud(&s.hear(0.2));
            assert!(after < held - 24., "{key}: {held} then {after}");
            s.hear(1.);
            assert_eq!(s.mixer.piano.sounding(), 0);
        }
    }

    #[test]
    fn the_pedal_holds_what_the_fingers_let_go() {
        let mut s = Stage::new();
        s.play(Touch::Pedal(true));
        s.play(Touch::Down(55, 0.6));
        let start = loud(&s.hear(0.4));
        s.play(Touch::Up(55));
        s.hear(0.4);
        assert!(loud(&s.hear(0.3)) > start - 20.);
        s.play(Touch::Pedal(false));
        s.hear(0.6);
        assert!(loud(&s.hear(0.2)) < start - 40.);
    }

    #[test]
    fn harder_is_louder_and_brighter() {
        let play = |force| {
            let mut s = Stage::new();
            s.hear(0.2);
            s.play(Touch::Down(60, force));
            let x = s.hear(0.4);
            let left: Vec<f32> = x.iter().step_by(2).copied().collect();
            let steps: Vec<f32> = left.windows(2).map(|w| w[1] - w[0]).collect();
            (loud(&left), loud(&steps) - loud(&left))
        };
        let (soft, middle, strong) = (play(0.35), play(0.6), play(0.95));
        assert!(soft.0 + 4. < middle.0 && middle.0 + 4. < strong.0, "{soft:?} {middle:?} {strong:?}");
        assert!(soft.1 < middle.1 && middle.1 < strong.1, "{soft:?} {middle:?} {strong:?}");
    }

    #[test]
    fn ten_fingers_at_full_force_neither_distort_nor_click() {
        let mut s = Stage::new();
        s.hear(0.3);
        s.play(Touch::Pedal(true));
        let hands = [36, 43, 48, 52, 55, 60, 64, 67, 72, 76];
        for key in hands {
            s.play(Touch::Down(key, 1.));
        }
        let x = s.hear(1.5);
        let most = x.iter().fold(0f32, |a, x| a.max(x.abs()));
        assert!(most < 0.9 && s.mixer.pressure > 0.7, "{most}, volume control at {}", s.mixer.pressure);
        // Struck once more while they still sound, then every damper at once.
        let struck = click(&x);
        for key in hands {
            s.play(Touch::Down(key, 1.));
        }
        let again = click(&s.hear(0.5));
        assert!(again < struck * 1.6, "{struck} then {again}");
        let before = click(&s.hear(0.2));
        s.play(Touch::Off);
        assert!(click(&s.hear(0.4)) < before * 1.5);
        s.hear(4.);
        assert!(loud(&s.hear(0.2)) < -70.);
    }

    #[test]
    fn a_storm_of_notes_leaves_nothing_hanging() {
        let mut s = Stage::new();
        s.play(Touch::Pedal(true));
        for i in 0..300u32 {
            s.play(Touch::Down(21 + (i * 37 % 88) as u8, 0.9));
            s.hear(0.01);
        }
        assert!(s.mixer.piano.sounding() <= STRINGS + 16);
        s.play(Touch::Off);
        s.hear(6.);
        assert_eq!(s.mixer.piano.sounding(), 0);
    }

    /// A scale over the whole keyboard, a chord without and with the pedal, and a short piece.
    /// `NULL_DEMO=piano.wav cargo test --release demo_piano -- --ignored`.
    #[test]
    #[ignore]
    fn demo_piano() {
        let path = std::env::var("NULL_DEMO").expect("set NULL_DEMO to the output file");
        let mut s = Stage::new();
        let white = (21..=108u8).filter(|k| !matches!(k % 12, 1 | 3 | 6 | 8 | 10));
        let scale: Vec<_> = white.enumerate().map(|(i, k)| (0.25 * i as f32, k, 0.24, 0.6)).collect();
        s.perform(&scale, &[], 1.5);
        println!("scale until {}", s.out.len() as f32 / 2. / RATE);
        for (force, pedal) in [(0.35, false), (0.6, false), (0.95, false), (0.6, true)] {
            let chord: Vec<_> = [48, 55, 64, 67, 72].map(|k| (0.2, k, 1.2, force)).into();
            s.perform(&chord, if pedal { &[0.] } else { &[] }, if pedal { 1.5 } else { 1. });
        }
        println!("chords until {}", s.out.len() as f32 / 2. / RATE);
        // Slow broken chords and a melody over them.
        let mut piece = Vec::new();
        let bars: [[u8; 4]; 8] = [[45, 52, 57, 60], [41, 48, 57, 60], [48, 55, 60, 64], [43, 50, 55, 59], [45, 52, 57, 60], [41, 48, 53, 57], [40, 47, 52, 56], [45, 52, 57, 60]];
        let melody: [&[(f32, u8, f32)]; 8] = [
            &[(0., 76, 1.5), (1.5, 74, 0.5), (2., 72, 1.), (3., 71, 1.)],
            &[(0., 72, 1.5), (1.5, 69, 0.5), (2., 69, 2.)],
            &[(0., 67, 1.), (1., 72, 1.), (2., 76, 1.5), (3.5, 79, 0.5)],
            &[(0., 78, 1.), (1., 79, 0.5), (1.5, 74, 2.5)],
            &[(0., 76, 1.5), (1.5, 74, 0.5), (2., 72, 1.), (3., 71, 1.)],
            &[(0., 72, 1.), (1., 77, 1.), (2., 81, 2.)],
            &[(0., 80, 1.5), (1.5, 76, 0.5), (2., 74, 1.), (3., 71, 1.)],
            &[(0., 69, 4.)],
        ];
        let beat = 0.62;
        for (b, (bar, tune)) in bars.iter().zip(melody).enumerate() {
            let at = b as f32 * 4. * beat;
            for (i, n) in [0, 1, 2, 3, 2, 1, 2, 1].into_iter().enumerate() {
                piece.push((at + i as f32 * beat / 2., bar[n], beat * 0.6, if i == 0 { 0.44 } else { 0.32 }));
            }
            for &(t, key, long) in tune {
                piece.push((at + t * beat + 0.012, key, long * beat, 0.5 + 0.012 * (key as f32 - 69.)));
            }
        }
        let pedal: Vec<f32> = (0..8).map(|b| b as f32 * 4. * beat + 0.02).collect();
        s.perform(&piece, &pedal, 4.);
        println!("piece until {}", s.out.len() as f32 / 2. / RATE);
        write_wav(&path, &s.out);
    }
}

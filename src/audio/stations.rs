//! What the radios of the city play (radio.rs): four stations, one recorded and three calculated.
//!
//! The recorded one is an electric piano with a drum box. The others are composed when somebody first
//! tunes in, on a thread in the background, which takes about a second for the one with the grand
//! piano. Until then there is only the hiss between two stations, as on any radio.
//!
//! * THE LAST PIANO plays the song from the music stand in the penthouse (`TUNE` in ../piano.rs).
//!   Whoever has heard it down in the street knows what to play up there.
//! * UNDERTOW: a kick drum, a chord and its echoes.
//! * NOBODY IS TALKING: somebody sends the same sentence in Morse code all night.
//!
//! Everything goes through a small speaker before it is stored: hardly any bass, hardly any
//! treble, and a little too loud for the paper cone.
use super::bank::{bank, Clip};
use super::dsp::{Dice, OnePole, RATE};
use super::grand;
use crate::piano::TUNE;
use std::f32::consts::TAU;
use std::sync::{Once, OnceLock};

pub const COUNT: usize = 4;
/// Samples per second. A small speaker has nothing above half of this.
const RATE_AIR: f32 = 22050.;
/// Beats per minute of the piano and of the drum, and their bars.
const SLOW: f32 = 63.;
const FAST: f32 = 118.;
const BARS: usize = 16;
/// What the last station sends, and how long one dot is.
const MESSAGE: &str = "WHAT YOU SOLD STILL KNOWS YOUR NAME";
const DOT: f32 = 0.082;

/// The recording of a station, or nothing while it is being made. The first call begins that.
pub fn clip(k: usize) -> Option<Clip> {
    static MADE: [OnceLock<Clip>; COUNT] = [const { OnceLock::new() }; COUNT];
    static BEGUN: [Once; COUNT] = [const { Once::new() }; COUNT];
    if k == 0 {
        return Some(bank().clip("loop_tape"));
    }
    BEGUN[k].call_once(|| {
        std::thread::spawn(move || MADE[k].get_or_init(|| compose(k)));
    });
    MADE[k].get().copied()
}

/// What is on the air after so many output frames. Exact numbers, because a minute of sound has
/// more samples than the shorter kind of number can tell apart.
pub fn sample(clip: &Clip, frames: f64) -> f32 {
    let size = clip.data.len();
    let at = (frames * clip.speed as f64) % size as f64;
    let i = at as usize % size;
    let (a, b) = (clip.data[i] as f32, clip.data[(i + 1) % size] as f32);
    (a + (b - a) * (at - i as f64) as f32) / 32768.
}

fn compose(k: usize) -> Clip {
    let sound = match k {
        1 => piano(),
        2 => undertow(),
        _ => morse(),
    };
    Clip { data: speaker(sound).leak(), speed: RATE_AIR / RATE }
}

/// A piece that is being written. What rings past its end goes on at its beginning, so there is no seam.
struct Reel(Vec<f32>);
impl Reel {
    fn new(seconds: f32) -> Self {
        Self(vec![0.; (seconds * RATE_AIR) as usize])
    }
    /// Add a note. `sound` gets the seconds since it began.
    fn note(&mut self, start: f32, long: f32, mut sound: impl FnMut(f32) -> f32) {
        let (from, size) = ((start * RATE_AIR) as usize, self.0.len());
        for i in 0..(long * RATE_AIR) as usize {
            self.0[(from + i) % size] += sound(i as f32 / RATE_AIR);
        }
    }
}

/// How much of the difference a low-pass takes over per sample, at the rate of the stations.
fn pass(hz: f32) -> f32 {
    1. - (-TAU * hz / RATE_AIR).exp()
}

/// The small speaker, and the same loudness for every station as for the recorded one.
fn speaker(sound: Vec<f32>) -> Vec<i16> {
    let level = |x: &[f32]| (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt().max(1e-6);
    let first = bank().clip("loop_tape").data;
    let wanted = level(&first.iter().map(|x| *x as f32 / 32768.).collect::<Vec<_>>());
    let (mut deep, mut high) = ([OnePole::default(); 2], [OnePole::default(); 2]);
    let (bass, treble) = (pass(150.), pass(5200.));
    let drive = 0.22 / level(&sound);
    let mut out = vec![0.; sound.len()];
    // Twice around, so that the filters begin as they end.
    for _ in 0..2 {
        for (to, x) in out.iter_mut().zip(&sound) {
            let x = deep[0].high(x * drive, bass);
            let x = deep[1].high(x, bass).tanh();
            let x = high[0].low(x, treble);
            *to = high[1].low(x, treble);
        }
    }
    let gain = wanted / level(&out);
    out.iter().map(|x| ((x * gain).clamp(-1., 1.) * 32000.) as i16).collect()
}

fn hertz(key: f32) -> f32 {
    440. * 2f32.powf((key - 69.) / 12.)
}

/// Late at night somebody plays the song from the penthouse, then answers it.
fn piano() -> Vec<f32> {
    let notes = grand::ready();
    let beat = 60. / SLOW;
    let mut reel = Reel::new(BARS as f32 * 4. * beat);
    let mut play = |at: f32, key: u8, long: f32, touch: u8, force: f32| {
        // The nearest recorded string, a little faster or slower.
        let near = |n: &&grand::Note| (n.key as i32 - key as i32).unsigned_abs() * 4 + n.touch.abs_diff(touch) as u32;
        let Some(n) = notes.iter().min_by_key(near) else { return };
        let step = n.tune * 2f32.powf((key as f32 - n.key as f32) / 12.) * RATE / RATE_AIR;
        let held = long * beat;
        reel.note(at * beat, held + 0.7, |t| {
            let i = (t * RATE_AIR * step) as usize;
            let Some(two) = n.data.get(i..i + 2) else { return 0. };
            let x = two.iter().map(|x| x[0] as f32 + x[1] as f32).sum::<f32>() / 131072.;
            x * force * if t > held { (-(t - held) * 9.).exp() } else { 1. }
        });
    };
    // The left hand: a bass note and three above it, bar by bar.
    let (e, c, g, d, a, b, gb) = ([40, 47, 52, 55], [36, 43, 52, 59], [43, 50, 55, 59], [38, 45, 54, 57], [45, 52, 57, 60], [47, 54, 57, 63], [47, 50, 55, 62]);
    for (bar, hand) in [e, c, g, d, e, a, b, e, c, gb, a, e, c, d, b, e].iter().enumerate() {
        for (k, i) in [0, 1, 2, 3, 2, 1].into_iter().enumerate() {
            // Never quite even. This is a person, and it is late.
            let late = 0.012 * ((bar * 7 + k * 5) % 4) as f32;
            let at = bar as f32 * 4. + [0., 0.5, 1., 1.5, 2.5, 3.][k] + late;
            play(at, hand[i], if k == 0 { 3.8 } else { 1.6 }, 0, if k == 0 { 0.62 } else { 0.34 });
        }
    }
    // The song itself: nine notes over three bars.
    const RHYTHM: [(f32, f32); 9] = [(0., 1.), (1., 1.), (2., 2.), (4., 1.5), (5.5, 0.5), (6., 2.), (8., 1.), (9., 1.), (10., 2.)];
    for (from, up) in [(0., 0), (32., 12)] {
        for (key, (at, long)) in TUNE.iter().zip(RHYTHM) {
            play(from + at, key + up, long * 1.1, 1, 0.95);
        }
    }
    // And what comes to mind after it.
    let answers: [(f32, u8, f32); 23] = [
        (14., 66, 1.), (15., 69, 1.), (16., 71, 1.), (17., 74, 1.), (18., 76, 2.), (20., 72, 1.5), (21.5, 71, 0.5), (22., 69, 2.),
        (24., 69, 1.), (25., 66, 1.), (26., 63, 2.), (28., 64, 3.5), (44., 71, 3.), (48., 72, 1.), (49., 71, 1.), (50., 67, 2.),
        (52., 69, 1.5), (53.5, 66, 2.5), (56., 71, 1.), (57., 69, 1.), (58., 66, 1.), (59., 63, 1.), (60., 64, 3.8),
    ];
    for (at, key, long) in answers {
        play(at + 0.02, key, long * 1.1, 1, 0.8);
    }
    reel.0
}

/// A drum under water, and a chord that takes a long time to be over.
fn undertow() -> Vec<f32> {
    let beat = 60. / FAST;
    let step = beat / 4.;
    let long = BARS as f32 * 4. * beat;
    let (mut drums, mut chords) = (Reel::new(long), Reel::new(long));
    let mut dice = Dice::new(0x0d0b);
    for n in 0..BARS * 4 {
        let at = n as f32 * beat;
        drums.note(at, 0.34, |t| {
            // The pitch falls as the skin comes to rest.
            let turns = 48. * t + 110. / 34. * (1. - (-34. * t).exp());
            (TAU * turns).sin() * (-t * 9.).exp() * 1.1
        });
        let mut hiss = OnePole::default();
        drums.note(at + beat * 0.5, 0.09, |t| hiss.high(dice.noise(), pass(6000.)) * (-t * 55.).exp() * 0.30);
        if n % 2 == 1 {
            let mut hiss = OnePole::default();
            drums.note(at, 0.16, |t| hiss.high(dice.noise(), pass(1500.)) * (-t * 28.).exp() * 0.24);
        }
    }
    for bar in 0..BARS {
        // Four bars each: D minor, the same again, B flat, C.
        let down = [0., 0., -4., -2.][bar / 4];
        let at = bar as f32 * 4. * beat;
        for s in [0., 3., 6., 10., 13.] {
            let hz = hertz(38. + down + if s == 13. { 12. } else { 0. });
            chords.note(at + s * step, step * 2.2, |t| {
                let x = (TAU * hz * t).sin() + 0.45 * (TAU * hz * 2. * t).sin() + 0.2 * (TAU * hz * 3. * t).sin();
                x * (t * 300.).min(1.) * (-t * 7.).exp() * 0.42
            });
        }
        // The chord opens and closes over the whole piece.
        let open = 500. + 1900. * (0.5 - 0.5 * (TAU * bar as f32 / BARS as f32).cos());
        for (s, force) in [(3., 1.), (10., 0.7)] {
            // It is thrown back every three sixteenths, darker each time.
            for echo in 0..7 {
                let mut soft = [OnePole::default(); 2];
                let k = pass(open * 0.80f32.powi(echo));
                let loud = force * 0.62f32.powi(echo) * 0.16;
                chords.note(at + (s + 3. * echo as f32) * step, 0.5, |t| {
                    let x: f32 = [50., 57., 60., 65., 64.]
                        .iter()
                        .enumerate()
                        // A sawtooth from its first overtones: nothing above what this rate can hold.
                        .map(|(i, key)| {
                            let turn = hertz(key + 12. + down) * (1. + 0.002 * i as f32) * t;
                            (1..=6).map(|h| (TAU * turn * h as f32).sin() / h as f32).sum::<f32>()
                        })
                        .sum();
                    let x = soft[0].low(x, k);
                    soft[1].low(x, k) * (t * 200.).min(1.) * (-t * 11.).exp() * loud
                });
            }
        }
    }
    // Every beat of the drum pushes everything else down for a moment.
    let duck = |i: usize| {
        let t = (i as f32 / RATE_AIR) % beat;
        0.35 + 0.65 * (t / (beat * 0.55)).min(1.)
    };
    drums.0.iter().zip(&chords.0).enumerate().map(|(i, (a, b))| a + b * duck(i)).collect()
}

/// Dots and dashes of a letter.
fn code(letter: char) -> &'static str {
    const CODE: [&str; 26] = [
        ".-", "-...", "-.-.", "-..", ".", "..-.", "--.", "....", "..", ".---", "-.-", ".-..", "--", "-.", "---", ".--.", "--.-", ".-.", "...", "-",
        "..-", "...-", ".--", "-..-", "-.--", "--..",
    ];
    CODE.get((letter as usize).wrapping_sub('A' as usize)).copied().unwrap_or("")
}

/// A tone that comes and goes, far away and never quite in tune.
fn morse() -> Vec<f32> {
    // When each sign begins and how long it is, in dots.
    let (mut at, mut signs) = (6., Vec::new());
    for letter in MESSAGE.chars() {
        if letter == ' ' {
            at += 4.;
            continue;
        }
        for sign in code(letter).chars() {
            let long = if sign == '-' { 3. } else { 1. };
            signs.push((at, long));
            at += long + 1.;
        }
        at += 2.;
    }
    let long = (at + 26.) * DOT;
    let mut reel = Reel::new(long);
    for (at, dots) in signs {
        let held = dots * DOT;
        reel.note(at * DOT, held + 0.01, |t| (TAU * 690. * t).sin() * (t * 250.).min(1.) * ((held + 0.01 - t) * 250.).clamp(0., 1.) * 0.8);
    }
    let mut dice = Dice::new(0x4e55);
    let (mut a, mut b) = (OnePole::default(), OnePole::default());
    let mut turn = 0f32;
    for (i, x) in reel.0.iter_mut().enumerate() {
        // Whole swings per round, so that end and beginning fit.
        let t = TAU * i as f32 / (long * RATE_AIR);
        let fade = 0.72 + 0.28 * (t * 5.).sin();
        turn = (turn + (1240. + 330. * (t * 2.).sin()) / RATE_AIR).fract();
        let hiss = b.high(a.low(dice.noise(), pass(3000.)), pass(400.));
        *x = *x * fade + hiss * (0.42 - 0.18 * fade) + (TAU * turn).sin() * 0.035;
    }
    reel.0
}

/// The sound between two stations: hiss, and a whistle that slides past.
#[derive(Default)]
pub struct Crackle {
    low: OnePole,
    high: OnePole,
    turn: f32,
    slide: f32,
}
impl Crackle {
    pub fn next(&mut self, dice: &mut Dice) -> f32 {
        self.slide = (self.slide + 1.9 / RATE).fract();
        let hz = 500. + 2600. * (0.5 + 0.5 * (TAU * self.slide).sin());
        self.turn = (self.turn + hz / RATE).fract();
        // Now and then a single loud crack.
        let crack = if dice.range(0., 1.) > 0.9993 { 5. } else { 1. };
        let hiss = self.high.high(self.low.low(dice.noise() * crack, 0.45), 0.07);
        hiss * 0.34 + (TAU * self.turn).sin() * 0.05
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_station_plays_without_a_seam_and_equally_loud() {
        let level = |x: &[i16]| (x.iter().map(|x| (*x as f32 / 32768.).powi(2)).sum::<f32>() / x.len() as f32).sqrt();
        let first = level(bank().clip("loop_tape").data);
        let made: Vec<Clip> = std::thread::scope(|s| (1..COUNT).map(|k| s.spawn(move || compose(k))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
        for (k, c) in made.iter().enumerate() {
            let seconds = c.data.len() as f32 / RATE_AIR;
            assert!((25. ..70.).contains(&seconds), "station {} lasts {seconds} s", k + 1);
            let loud = level(c.data) / first;
            assert!((0.8..1.2).contains(&loud), "station {} is {loud} times as loud", k + 1);
            // The step from the last sample to the first is no larger than steps elsewhere.
            let most = c.data.windows(2).map(|w| (w[1] as i32 - w[0] as i32).abs()).max().unwrap();
            assert!((c.data[0] as i32 - c.data[c.data.len() - 1] as i32).abs() <= most);
            // No five seconds without anything.
            let quiet = c.data.chunks(5 * RATE_AIR as usize).map(level).fold(9., f32::min);
            assert!(quiet > first * 0.2, "station {} falls silent: {quiet}", k + 1);
        }
        if let Ok(path) = std::env::var("NULL_RADIO") {
            for (k, c) in made.iter().enumerate() {
                let data: Vec<u8> = c.data.iter().flat_map(|x| x.to_le_bytes()).collect();
                std::fs::write(format!("{path}-{}.raw", k + 1), data).unwrap();
            }
        }
    }

    #[test]
    fn the_message_can_be_written_in_morse_code() {
        assert_eq!((code('S'), code('O'), code('Q')), ("...", "---", "--.-"));
        assert!(MESSAGE.chars().all(|c| c == ' ' || !code(c).is_empty()));
    }
}

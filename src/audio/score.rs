//! The soundtrack: six layers that fade in and out with the danger.
//!
//! The music is calculated rather than recorded, which keeps the download small
//! and lets every layer be made separately. All six are written to the same
//! tempo and chords, so any mix of them sounds intentional. The game picks the
//! mix from [`Ambience::tension`]:
//!
//! ```text
//!             calm    noticed   searching   combat
//!   pad       ######  ######    #####       ###      slow chords, always there
//!   bells     #####   ##                             a sparse, lonely tune
//!   ticks             ###       ######      ###      metal ticks and a heartbeat
//!   pulse                       #####       ######   a low repeating bass figure
//!   drums                                   ######   industrial percussion
//!   growl                                   #####    distorted bass and alarm notes
//! ```
//!
//! Changes wait for the music. A rise in danger comes in on the next beat, soon
//! enough to feel like a reaction. Calming down waits for the next bar and fades
//! slowly, so a guard losing interest for a second doesn't chop the music up.
//!
//! Layers are prepared at startup on background threads, which takes a fraction
//! of a second. Until then the score is silent.
use super::dsp::{cutoff, Dice, Glide, OnePole, Svf, Tune, BLOCK, RATE};
use super::reverb::Reverb;
use super::Ambience;
use std::f32::consts::TAU;
use std::sync::OnceLock;

/// 96 beats per minute. One bar is then exactly 2.5 seconds, a whole number of
/// samples, so bars never drift against each other.
const BAR: usize = 110_250;
/// Frames in one beat, rounded down.
const BEAT: usize = BAR / 4;
/// The chord sequence: four chords of four bars, 40 seconds in all.
const BARS: usize = 16;

/// A layer. Percussion repeats sooner than the chords do, so its length differs.
struct Layer {
    /// Left and right samples, 16-bit to halve the memory.
    data: Vec<[i16; 2]>,
}

/// Layers in the score, always in the order pad, bells, ticks, pulse, drums, growl.
const LAYERS: usize = 6;
/// The bass figure's place in the list. Its tone follows tension too.
const PULSE: usize = 3;

/// Volume of each layer at four levels of tension: 0, 0.25, 0.5 and 1. Order is
/// pad, bells, ticks, pulse, drums, growl. In between, volumes are blended.
const PLAN: [(f32, [f32; LAYERS]); 4] = [
    (0., [1., 0.85, 0., 0., 0., 0.]),
    (0.25, [1., 0.35, 0.45, 0., 0., 0.]),
    (0.5, [0.8, 0., 1., 0.8, 0., 0.]),
    (1., [0.5, 0., 0.6, 1., 1., 0.85]),
];

/// Layer volumes for any tension, blending the two nearest rows of [`PLAN`].
fn plan(tension: f32) -> [f32; LAYERS] {
    let tension = tension.clamp(0., 1.);
    let i = PLAN.iter().rposition(|p| p.0 <= tension).unwrap_or(0);
    let (from, a) = PLAN[i];
    let (to, b) = PLAN[(i + 1).min(PLAN.len() - 1)];
    let t = if to > from {
        (tension - from) / (to - from)
    } else {
        0.
    };
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
}

// --- Playback --------------------------------------------------------------

/// Plays the finished layers and decides when their volumes may change.
#[derive(Default)]
pub struct Score {
    /// Playhead in frames. All layers share it, which is what keeps them in time.
    position: f64,
    /// Tension as the music understands it: changes only on a beat or a bar.
    heard: f32,
    /// The beat now playing, used to notice when the next one begins.
    beat: usize,
    /// Volume of each layer, sliding towards the plan.
    volume: [Glide; LAYERS],
    /// Closed when calm, so the bass is a murmur. Danger opens it to a snarl.
    pulse_filter: [OnePole; 2],
    open: Glide,
    /// Overclock dulls the whole score as well as slowing it.
    drag: Glide,
    drag_filter: [OnePole; 2],
    started: bool,
}

/// The finished layers, empty until composed. The first call starts the work on a
/// background thread, so the game never waits for its music.
fn layers() -> &'static OnceLock<Vec<Layer>> {
    static READY: OnceLock<Vec<Layer>> = OnceLock::new();
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        std::thread::spawn(|| READY.get_or_init(compose));
    });
    &READY
}

impl Score {
    /// Block until the layers exist. Only tests need this.
    #[cfg(test)]
    pub fn wait(&self) {
        while layers().get().is_none() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    /// Add the score to `out`. `pace` slows it like a tape during Overclock.
    pub fn mix(&mut self, out: &mut [[f32; 2]], scene: &Ambience, pace: f32) {
        let frames = out.len();
        debug_assert!(frames <= BLOCK);
        let Some(layers) = layers().get() else {
            return;
        };
        // Act on a new beat, or at once if nothing has played yet.
        let beat = self.position as usize / BEAT;
        if beat != self.beat || !self.started {
            let rising = scene.tension > self.heard;
            if rising || beat % 4 == 0 || !self.started {
                self.heard = scene.tension;
            }
            self.beat = beat;
            self.started = true;
        }
        let wanted = plan(self.heard);
        for (volume, wanted) in self.volume.iter_mut().zip(wanted) {
            let rising = wanted > volume.value();
            volume.aim(wanted, if rising { 0.18 } else { 1.4 }, frames);
        }
        self.open.aim(self.heard, 0.8, frames);
        self.drag.aim(((1. - pace) * 2.).clamp(0., 1.), 0.1, frames);
        let bass_tone = cutoff(260. + 2600. * self.open.value() * self.open.value());
        // At normal speed the cutoff is so high that the filter does nothing.
        let drag_tone = cutoff(18000. * (700f32 / 18000.).powf(self.drag.value()));

        // Mix one layer at a time across the block. Wrapping the playhead needs a
        // division, so it is done once per layer here instead of once per sample.
        let mut sum = [[0f32; 2]; BLOCK];
        for (i, (layer, volume)) in layers.iter().zip(&mut self.volume).enumerate() {
            if volume.silent() {
                continue;
            }
            let length = layer.data.len();
            let start = self.position % length as f64;
            for (n, slot) in sum[..frames].iter_mut().enumerate() {
                let position = start + pace as f64 * n as f64;
                let at = position as usize;
                let part = (position - at as f64) as f32;
                // At most one step past the end, where the loop begins again.
                let wrap = |k: usize| if k >= length { k - length } else { k };
                let (a, b) = (layer.data[wrap(at)], layer.data[wrap(at + 1)]);
                let level = volume.next() * (1. / 32768.);
                for ear in 0..2 {
                    let mut s = a[ear] as f32 + (b[ear] as f32 - a[ear] as f32) * part;
                    if i == PULSE {
                        s = self.pulse_filter[ear].low(s, bass_tone);
                    }
                    slot[ear] += s * level;
                }
            }
        }
        self.position += pace as f64 * frames as f64;
        for (frame, sum) in out.iter_mut().zip(&sum) {
            for ear in 0..2 {
                let dull = self.drag_filter[ear].low(sum[ear], drag_tone);
                frame[ear] += if self.drag.value() > 1e-3 {
                    dull
                } else {
                    sum[ear]
                };
            }
        }
        // Every layer's length divides this, so wrapping here is inaudible.
        let whole = (BARS * BAR) as f64;
        if self.position >= whole {
            self.position -= whole;
            self.beat = usize::MAX;
        }
    }
}

// --- Composition -----------------------------------------------------------

/// Chords as MIDI note numbers, where 60 is middle C and each step is a semitone.
/// D minor 9, B flat major 9, G minor 9, then A suspended, which resolves to A
/// major halfway through. That raised note is what pulls the loop back to D.
const CHORDS: [&[u8]; 5] = [
    &[38, 45, 53, 60, 64],
    &[34, 46, 53, 57, 62],
    &[31, 43, 53, 58, 62],
    &[33, 45, 52, 55, 62],
    &[33, 45, 52, 57, 61],
];
/// Which chord plays from which bar, and for how many bars.
const PROGRESSION: [(usize, usize, usize); 5] =
    [(0, 0, 4), (1, 4, 4), (2, 8, 4), (3, 12, 2), (4, 14, 2)];

/// Bass note for each bar.
fn root(bar: usize) -> u8 {
    [38, 34, 31, 33][bar / 4 % 4]
}

/// Frequency of a MIDI note. Twelve steps double it, and note 69 is 440 Hz.
fn hertz(note: f32) -> f32 {
    440. * 2f32.powf((note - 69.) / 12.)
}

/// A layer being written. Notes that run past the end carry on from the start,
/// so the tail of the last bar rings into the first and the loop has no seam.
struct Tape {
    data: Vec<[f32; 2]>,
}

impl Tape {
    /// A silent tape of this many bars.
    fn new(bars: usize) -> Self {
        Self {
            data: vec![[0.; 2]; bars * BAR],
        }
    }
    /// Add one note. `sound` maps seconds since the start to a sample.
    /// `side` places it from -1 (left) to 1 (right).
    fn note(&mut self, start: usize, seconds: f32, side: f32, mut sound: impl FnMut(f32) -> f32) {
        let length = self.data.len();
        let (left, right) = ((1. - side).sqrt(), (1. + side).sqrt());
        for i in 0..(seconds * RATE) as usize {
            let sample = sound(i as f32 / RATE);
            let slot = &mut self.data[(start + i) % length];
            slot[0] += sample * left;
            slot[1] += sample * right;
        }
    }
    /// Run an effect over the loop twice and keep the second pass. By then its
    /// memory holds the end of the loop, exactly as when playing round and round.
    fn process(&mut self, mut effect: impl FnMut(usize, [f32; 2]) -> [f32; 2]) {
        for keep in [false, true] {
            for i in 0..self.data.len() {
                let wet = effect(i, self.data[i]);
                if keep {
                    self.data[i] = wet;
                }
            }
        }
    }
    /// Place the layer in a large dark space.
    fn space(&mut self, amount: f32) {
        let mut hall = Reverb::default();
        let dry = self.data.clone();
        for keep in [false, true] {
            for (at, input) in dry.chunks(BLOCK).enumerate() {
                let mut wet = [[0.; 2]; BLOCK];
                hall.mix(input, &mut wet[..input.len()], 0.95, 0.);
                if keep {
                    let start = at * BLOCK;
                    for (slot, wet) in self.data[start..].iter_mut().zip(&wet[..input.len()]) {
                        slot[0] += wet[0] * amount;
                        slot[1] += wet[1] * amount;
                    }
                }
            }
        }
    }
    /// Scale so the loudest quarter second has the given RMS level, then store.
    /// It makes the volumes in [`PLAN`] mean the same thing for every layer.
    fn finish(self, level: f32) -> Layer {
        let loudest = self
            .data
            .chunks(RATE as usize / 4)
            .map(|c| {
                c.iter().map(|f| f[0] * f[0] + f[1] * f[1]).sum::<f32>() / (2 * c.len()) as f32
            })
            .fold(0., f32::max)
            .sqrt();
        let gain = level / loudest.max(1e-6);
        Layer {
            data: self
                .data
                .iter()
                .map(|f| f.map(|x| ((x * gain).tanh() * 32000.) as i16))
                .collect(),
        }
    }
}

/// A sawtooth wave: every overtone at once, the raw material of synth sound.
/// A plain ramp has an infinitely sharp edge, which digital audio folds back into
/// harsh false notes. Rounding the edge over one sample ("PolyBLEP") prevents it.
/// The field is the position in the wave, 0..1.
struct Saw(f32);
impl Saw {
    /// The next sample at this pitch, which may change from one to the next.
    fn next(&mut self, hz: f32) -> f32 {
        let step = hz / RATE;
        self.0 = (self.0 + step).fract();
        let p = self.0;
        let edge = if p < step {
            let t = p / step;
            t + t - t * t - 1.
        } else if p > 1. - step {
            let t = (p - 1.) / step;
            t * t + t + t + 1.
        } else {
            0.
        };
        2. * p - 1. - edge
    }
}

/// The purest tone, with no overtones. One cycle for each whole number of `phase`.
fn sine(phase: f32) -> f32 {
    (TAU * phase).sin()
}

/// Volume curve that rises over `rise` seconds and falls over the last `fall`.
fn swell(t: f32, length: f32, rise: f32, fall: f32) -> f32 {
    let up = (t / rise).min(1.);
    let down = ((length - t) / fall).clamp(0., 1.);
    (up * down * std::f32::consts::FRAC_PI_2).sin()
}

/// Slow chords. Each note is a pair of slightly mistuned saws, one per side. The
/// mismatch drifts in and out of step and gives the sound its width and motion.
fn pad() -> Layer {
    let mut tape = Tape::new(BARS);
    let mut dice = Dice::new(11);
    for (chord, bar, bars) in PROGRESSION {
        // Overlap into the next chord so one melts into the other.
        let length = (bars * BAR) as f32 / RATE + 2.2;
        for (n, &note) in CHORDS[chord].iter().enumerate() {
            let hz = hertz(note as f32);
            let level = if n == 0 { 0.9 } else { 0.5 };
            for side in [-1f32, 1.] {
                let mut saw = Saw(dice.range(0., 1.));
                let detune = 1. + side * 0.0028;
                tape.note(bar * BAR, length, side * 0.7, |t| {
                    saw.next(hz * detune) * swell(t, length, 1.8, 2.4) * level
                });
            }
            if n == 0 {
                // A pure tone under the root: felt more than heard.
                tape.note(bar * BAR, length, 0., |t| {
                    sine(hz * t) * swell(t, length, 1.2, 2.4) * 0.9
                });
            }
        }
    }
    // The filter opens and closes twice per loop, like slow breathing.
    let mut filters = [Svf::default(); 2];
    let whole = (BARS * BAR) as f32;
    let mut tune = Tune::new(300., 0.8);
    tape.process(|i, x| {
        if i % BLOCK == 0 {
            let t = i as f32 / whole;
            tune = Tune::new(
                430. - 190. * (TAU * 2. * t).cos() + 60. * (TAU * 7. * t).sin(),
                0.8,
            );
        }
        [filters[0].run(x[0], &tune).0, filters[1].run(x[1], &tune).0]
    });
    tape.space(1.1);
    tape.finish(0.062)
}

/// The tune, heard only when nobody is looking for the player. Three notes and a
/// long silence per chord. Times are bar and sixteenth, then note and strength.
const TUNE: [(usize, usize, u8, f32); 21] = [
    (0, 4, 69, 0.7),
    (0, 10, 76, 0.5),
    (1, 2, 74, 0.6),
    (2, 8, 65, 0.35),
    (3, 0, 69, 0.3),
    (4, 4, 74, 0.65),
    (4, 10, 77, 0.5),
    (5, 2, 72, 0.5),
    (6, 8, 69, 0.35),
    (8, 4, 70, 0.6),
    (8, 10, 74, 0.5),
    (9, 2, 69, 0.55),
    (10, 8, 65, 0.3),
    (11, 6, 67, 0.3),
    (12, 4, 64, 0.6),
    (12, 10, 67, 0.5),
    (13, 2, 69, 0.45),
    (14, 0, 69, 0.45),
    (14, 12, 73, 0.4),
    (15, 8, 76, 0.28),
    (15, 14, 73, 0.18),
];

/// Play [`TUNE`] on soft bells in a large space.
fn bells() -> Layer {
    let mut tape = Tape::new(BARS);
    for (i, &(bar, step, note, strength)) in TUNE.iter().enumerate() {
        let hz = hertz(note as f32);
        let start = bar * BAR + step * BAR / 16;
        let side = if i % 2 == 0 { -0.35 } else { 0.35 };
        // One sine bending another gives the glassy strike of an electric piano.
        // Two echoes a dotted eighth apart fade towards the opposite side.
        for (echo, level) in [(0, 1.), (1, 0.38), (2, 0.16)] {
            let side = if echo % 2 == 0 { side } else { -side };
            tape.note(start + echo * BAR * 3 / 16, 4.5, side, |t| {
                let bend = sine(hz * 2. * t) * (1.1 * strength) * (-t * 3.5).exp();
                let body = (TAU * hz * t + bend).sin() + 0.25 * sine(hz * 1.003 * t);
                body * (-t * 1.35).exp() * (t * 250.).min(1.) * strength * level * (4.5 - t).min(1.)
            });
        }
    }
    let mut soft = [OnePole::default(); 2];
    let tone = cutoff(2400.);
    tape.process(|_, x| [soft[0].low(x[0], tone), soft[1].low(x[1], tone)]);
    tape.space(1.6);
    tape.finish(0.05)
}

/// A drum hit: a sine that drops quickly in pitch, like a loosening skin.
fn kick(t: f32, from: f32, to: f32, fall: f32, fade: f32) -> f32 {
    // Phase is the running total of frequency, written out for this curve.
    let phase = to * t + (from - to) / fall * (1. - (-t * fall).exp());
    sine(phase) * (-t * fade).exp() * (t * 700.).min(1.)
}

/// Ticks and a heartbeat for suspicion: small, close, and slightly irregular.
fn ticks() -> Layer {
    let mut tape = Tape::new(4);
    let mut dice = Dice::new(23);
    for bar in 0..4 {
        for (step, level) in [(0, 0.9), (3, 0.55)] {
            tape.note(bar * BAR + step * BAR / 16, 0.4, 0., |t| {
                kick(t, 88., 44., 26., 11.) * level
            });
        }
        for step in 0..16 {
            // Accents fall on the off-beats. Every fourth step is left empty.
            let level = [0., 0.16, 0.3, 0.1][step % 4] * dice.range(0.6, 1.);
            if level == 0. || (bar == 3 && step == 14) {
                continue;
            }
            let mut thin = OnePole::default();
            let k = cutoff(6200.);
            let mut grain = dice;
            tape.note(
                bar * BAR + step * BAR / 16,
                0.06,
                dice.range(-0.6, 0.6),
                |t| thin.high(grain.noise(), k) * (-t * 85.).exp() * level,
            );
        }
        // A struck pipe, somewhere behind, every other bar.
        if bar % 2 == 1 {
            tape.note(bar * BAR + 12 * BAR / 16, 1.1, 0.5, |t| {
                [(311., 1.), (742., 0.6), (1187., 0.4)]
                    .iter()
                    .map(|(hz, a)| sine(hz * t) * a)
                    .sum::<f32>()
                    * (-t * 6.).exp()
                    * (t * 900.).min(1.)
                    * 0.07
            });
        }
    }
    tape.space(0.5);
    tape.finish(0.085)
}

/// The bass figure for searching and combat. Gaps matter as much as notes: the
/// pattern leans forward by avoiding the beats after the first.
fn pulse() -> Layer {
    let mut tape = Tape::new(BARS);
    // Loudness of each sixteenth note in a bar. Zero is a rest.
    const PATTERN: [f32; 16] = [
        1., 0., 0., 0.7, 0., 0., 0.85, 0., 0.55, 0., 0.7, 0., 0., 0.8, 0., 0.5,
    ];
    for bar in 0..BARS {
        for (step, &level) in PATTERN.iter().enumerate() {
            if level == 0. {
                continue;
            }
            // The last push of every fourth bar steps up a semitone. It clashes
            // on purpose, and the next bar settles it.
            let lift = f32::from(u8::from(bar % 4 == 3 && step >= 13));
            let hz = hertz(root(bar) as f32 + lift);
            let (mut a, mut b) = (Saw(0.), Saw(0.3));
            let mut filter = Svf::default();
            tape.note(bar * BAR + step * BAR / 16, 0.34, 0., |t| {
                // Each note starts bright and closes quickly: a pluck.
                let tune = Tune::new(180. + 1900. * level * (-t * 16.).exp(), 1.4);
                let raw = a.next(hz) + b.next(hz * 2.006) * 0.4;
                let body = filter.run(raw, &tune).0 + sine(hz * t) * 0.7;
                body * (-t * 5.).exp() * (t * 500.).min(1.) * ((0.34 - t) * 40.).min(1.) * level
            });
        }
    }
    tape.finish(0.11)
}

/// Combat percussion: a heavy uneven kick, a clanging backbeat, and metal hats.
fn drums() -> Layer {
    let mut tape = Tape::new(8);
    let mut dice = Dice::new(41);
    for bar in 0..8 {
        let last = bar % 4 == 3;
        let kicks: &[usize] = if last {
            &[0, 6, 10, 13, 15]
        } else {
            &[0, 6, 10]
        };
        for &step in kicks {
            tape.note(bar * BAR + step * BAR / 16, 0.45, 0., |t| {
                // Overdriving the drum flattens its peaks: heavier, not louder.
                (kick(t, 210., 46., 34., 8.) * 2.4).tanh()
            });
        }
        for step in [4, 12] {
            let mut grain = dice;
            dice.noise();
            let mut band = Svf::default();
            let tune = Tune::new(1750., 0.9);
            tape.note(bar * BAR + step * BAR / 16, 0.5, 0., |t| {
                let burst = band.run(grain.noise(), &tune).1 * (-t * 15.).exp();
                // Unrelated pitches, as in a struck girder instead of a drum.
                let ring: f32 = [(187., 1.), (433., 0.7), (691., 0.5), (1153., 0.35)]
                    .iter()
                    .map(|(hz, a)| sine(hz * t) * a)
                    .sum();
                (burst * 2.2 + ring * 0.3 * (-t * 11.).exp()).tanh() * 0.75 * (t * 1500.).min(1.)
            });
        }
        for step in 0..16 {
            let accent = [0.5, 0.2, 0.42, 0.26][step % 4];
            let long = step == 14 && bar % 2 == 1;
            let mut thin = OnePole::default();
            let k = cutoff(7000.);
            let mut grain = Dice::new(977 + (bar * 16 + step) as u32 * 7919);
            let (seconds, fade) = if long { (0.3, 14.) } else { (0.07, 70.) };
            tape.note(
                bar * BAR + step * BAR / 16,
                seconds,
                if step % 2 == 0 { -0.3 } else { 0.35 },
                |t| thin.high(grain.noise(), k) * (-t * fade).exp() * accent * 0.42,
            );
        }
        if last {
            for (i, step) in [11, 12, 14].into_iter().enumerate() {
                let hz = 150. - 28. * i as f32;
                tape.note(
                    bar * BAR + step * BAR / 16,
                    0.4,
                    0.4 - 0.4 * i as f32,
                    |t| kick(t, hz * 1.6, hz * 0.62, 18., 9.) * 0.6,
                );
            }
        }
    }
    tape.space(0.35);
    tape.finish(0.17)
}

/// Combat bass and alarm notes: two saws far enough out of tune to beat against
/// each other, opened and closed in eighth notes, then distorted.
fn growl() -> Layer {
    let mut tape = Tape::new(BARS);
    for bar in 0..BARS {
        let hz = hertz(root(bar) as f32 + 12.);
        let seconds = BAR as f32 / RATE;
        for side in [-1f32, 1.] {
            let (mut a, mut b) = (Saw(0.1), Saw(0.6));
            let mut filter = Svf::default();
            let mut tune = Tune::new(400., 2.);
            let mut count = 0;
            tape.note(bar * BAR, seconds, side * 0.8, |t| {
                if count % 32 == 0 {
                    let eighth = (t / seconds * 8.).fract();
                    let open = (1. - eighth) * (1. - eighth);
                    tune = Tune::new(170. + (500. + 40. * bar as f32) * open, 2.2);
                }
                count += 1;
                let raw = a.next(hz * (1. + side * 0.006)) + b.next(hz * (1. - side * 0.009));
                (filter.run(raw, &tune).0 * 1.8).tanh()
                    * 0.55
                    * (t * 200.).min(1.)
                    * ((seconds - t) * 60.).min(1.)
            });
        }
        // High repeated notes from the chord, only in the second half of each
        // phrase so they keep their edge.
        if bar % 4 >= 2 {
            let chord = CHORDS[PROGRESSION.iter().rfind(|p| p.1 <= bar).unwrap().0];
            for step in 0..16 {
                if step % 8 == 7 {
                    continue;
                }
                let note = chord[2 + step % 3] as f32 + 24.;
                let hz = hertz(note);
                let mut saw = Saw(0.);
                let mut filter = Svf::default();
                let tune = Tune::new(hz * 1.6, 1.2);
                tape.note(
                    bar * BAR + step * BAR / 16,
                    0.16,
                    if step % 2 == 0 { -0.5 } else { 0.5 },
                    |t| {
                        filter.run(saw.next(hz), &tune).0
                            * (-t * 22.).exp()
                            * (t * 700.).min(1.)
                            * 0.2
                    },
                );
            }
        }
    }
    tape.space(0.4);
    tape.finish(0.085)
}

/// Write all six layers at once, one thread each. Order matches [`PLAN`].
fn compose() -> Vec<Layer> {
    std::thread::scope(|threads| {
        [pad, bells, ticks, pulse, drums, growl]
            .map(|write| threads.spawn(write))
            .into_iter()
            .map(|thread| thread.join().expect("score layer"))
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Layers of odd length would drift apart, and a rough seam would tick once
    /// every loop.
    #[test]
    fn layers_share_the_loop_and_have_no_seam() {
        for layer in compose() {
            // A length that divides the loop keeps every layer in step forever.
            assert_eq!(BARS * BAR % layer.data.len(), 0);
            let value = |i: usize| layer.data[i % layer.data.len()][0] as f32 / 32768.;
            let n = layer.data.len();
            // The step across the seam is no bigger than steps elsewhere.
            let seam = (value(n) - value(n - 1)).abs();
            let usual = (0..n)
                .map(|i| (value(i + 1) - value(i)).abs())
                .fold(0., f32::max);
            assert!(seam <= usual, "seam {seam} against {usual}");
            assert!((0..n).any(|i| value(i).abs() > 0.02));
        }
    }

    /// The timing rule from the top of this file.
    #[test]
    fn danger_enters_on_a_beat_and_leaves_on_a_bar() {
        let mut score = Score::default();
        score.wait();
        let mut scene = Ambience::default();
        let mut run = |score: &mut Score, frames: usize, tension: f32| {
            scene.tension = tension;
            for _ in 0..frames / BLOCK {
                score.mix(&mut [[0.; 2]; BLOCK], &scene, 1.);
            }
        };
        run(&mut score, BEAT / 2, 0.);
        run(&mut score, BEAT / 4, 1.);
        assert_eq!(score.heard, 0., "should wait for the beat");
        run(&mut score, BEAT / 2, 1.);
        assert_eq!(score.heard, 1.);
        run(&mut score, BEAT, 0.);
        assert_eq!(score.heard, 1., "should hold until the bar");
        run(&mut score, BAR, 0.);
        assert_eq!(score.heard, 0.);
    }

    /// Values between two rows of the plan are mixed, and extremes are clamped.
    #[test]
    fn plan_blends_between_levels() {
        assert_eq!(plan(0.), PLAN[0].1);
        assert_eq!(plan(2.), PLAN[3].1);
        let middle = plan(0.75);
        assert!((middle[4] - 0.5).abs() < 1e-6);
    }
}

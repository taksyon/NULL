//! Unpacks the recordings of the grand piano.
//!
//! `tools/pack_piano.py` made them small and documents the layout: 66 notes of a real
//! Steinway, 8 minutes, in under 2 MB. This file does the same steps backwards. It
//! takes a good part of a second, so it is done by helpers in the background when the player first
//! comes near the instrument ([`wake`]), and only once.
use super::dsp::RATE;
use std::f32::consts::PI;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Once, OnceLock};

/// One recorded note.
pub struct Note {
    /// 60 is the C in the middle, one more is a semitone up.
    pub key: u8,
    /// 0 softly, 1 firmly, 2 strongly struck.
    pub touch: u8,
    /// Source samples per output sample that put it exactly in tune.
    pub tune: f32,
    /// Left and right ear.
    pub data: Vec<[i16; 2]>,
}

/// Strengths of frequency per piece, and how far apart the pieces begin.
const HOP: usize = 1024;
/// The bands of frequencies that share a step size, as in the packer.
const EDGES: [usize; 26] = [
    0, 4, 8, 12, 16, 20, 24, 28, 32, 38, 44, 52, 62, 74, 88, 106, 128, 154, 186, 224, 270, 326, 394, 476, 575, 700,
];
const LEVELS: [i32; 12] = [1, 2, 3, 4, 5, 7, 9, 12, 16, 22, 30, 45];
const LONG: usize = 15;

static NOTES: OnceLock<Vec<Note>> = OnceLock::new();

/// Begin to unpack, unless that has happened. Returns at once.
pub fn wake() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        std::thread::spawn(|| {
            NOTES.get_or_init(unpack);
        });
    });
}

/// The notes, ordered by key and touch, or nothing while they are being unpacked.
pub fn notes() -> &'static [Note] {
    NOTES.get().map_or(&[], |n| n)
}

/// The notes for whoever has the time to wait: a thread that writes the program of a radio
/// (stations.rs), or a test.
pub fn ready() -> &'static [Note] {
    NOTES.get_or_init(unpack)
}

fn unpack() -> Vec<Note> {
    let file: &[u8] = include_bytes!("../../assets/sfx/piano.bin");
    let word = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap()) as usize;
    assert!(file.starts_with(b"NPF1"), "Run python3 -B tools/pack_piano.py");
    let count = word(4);
    let next = AtomicUsize::new(0);
    // Whoever is done takes the next note. The game needs the other processors for itself.
    let work = || {
        let turn = Turn::new();
        let mut done = Vec::new();
        loop {
            let i = next.fetch_add(1, Relaxed);
            if i >= count {
                return done;
            }
            let row = 8 + 16 * i;
            let cents = i16::from_le_bytes([file[row + 2], file[row + 3]]) as f32 / 100.;
            let stream = &file[word(row + 8)..][..word(row + 12)];
            done.push(even(file[row], file[row + 1], cents, decode(stream, word(row + 4), &turn)));
        }
    };
    let mut notes: Vec<Note> = std::thread::scope(|s| {
        let helpers: Vec<_> = (0..3).map(|_| s.spawn(work)).collect();
        helpers.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    notes.sort_by_key(|n| (n.key, n.touch));
    notes
}

/// Read a curve, given as points, at `x`.
fn curve(points: &[(f32, f32)], x: f32) -> f32 {
    let i = points.partition_point(|p| p.0 <= x).clamp(1, points.len() - 1);
    let (a, b) = (points[i - 1], points[i]);
    a.1 + (b.1 - a.1) * ((x - a.0) / (b.0 - a.0)).clamp(0., 1.)
}

/// What a piano technician does: no key louder, shorter or more out of tune than its neighbours.
/// The three touches come out equally loud here. How loud they are played is up to piano.rs.
fn even(key: u8, touch: u8, cents: f32, sound: Vec<[f32; 2]>) -> Note {
    let k = key as f32;
    let level = |from: f32, to: f32| {
        let part = &sound[(from * RATE) as usize..((to * RATE) as usize).min(sound.len())];
        10. * (part.iter().map(|x| x[0] * x[0] + x[1] * x[1]).sum::<f32>() / 2. / part.len() as f32 + 1e-12).log10()
    };
    let start = level(0., 0.4);
    // In decibels: how loud the first moment is, and how much of it is left a second later.
    let gain = curve(&[(22., -17.), (48., -17.5), (72., -18.5), (84., -21.), (96., -25.), (104., -28.)], k) - start;
    let left = curve(&[(22., -6.), (36., -8.), (48., -11.), (60., -14.), (72., -15.), (84., -21.), (96., -31.)], k);
    let sing = (left - (level(1., 1.2) - start)).clamp(-4., 6.);
    // Bass strings are stiff, and their overtones too high. So the bass is tuned a little low
    // and the treble a little high, or octaves would not sound pure.
    let wanted = curve(&[(22., -20.), (36., -10.), (48., -3.), (60., 0.), (80., 0.), (96., 8.), (104., 15.)], k);
    let mut data: Vec<[i16; 2]> = Vec::with_capacity(sound.len());
    for (i, x) in sound.iter().enumerate() {
        let t = i as f32 / RATE;
        let volume = 10f32.powf((gain + sing * super::dsp::smoothstep(0., 1.2, t)) / 20.);
        // A millisecond to begin in, against a click.
        let begin = (t * 1000.).min(1.);
        // The loudest first moment would pass full scale. piano.rs gives back what is lost here.
        data.push(x.map(|x| (x * volume * begin * 32768. * HEADROOM) as i16));
    }
    Note { key, touch, tune: 2f32.powf((wanted - cents) / 1200.), data }
}

/// The notes are stored this much quieter than they were measured, so that no peak is cut off.
pub const HEADROOM: f32 = 0.6;

/// Reads yes and no from the stream. See `Coder` in the packer.
struct Reader<'a> {
    data: &'a [u8],
    code: u32,
    wide: u32,
}

/// Two guesses that an answer is no: one learns fast, one is steady.
type Odds = [u32; 2];
const FRESH: Odds = [32768; 2];

impl<'a> Reader<'a> {
    fn new(data: &'a [u8]) -> Self {
        let mut r = Self { data, code: 0, wide: u32::MAX };
        for _ in 0..4 {
            r.byte();
        }
        r
    }
    fn byte(&mut self) {
        let next = self.data.split_first().map_or(0, |(b, rest)| {
            self.data = rest;
            *b
        });
        self.code = self.code << 8 | next as u32;
    }
    #[inline]
    fn settle(&mut self) {
        while self.wide < 1 << 24 {
            self.wide <<= 8;
            self.byte();
        }
    }
    #[inline]
    fn bit(&mut self, odds: &mut Odds) -> bool {
        let [a, b] = *odds;
        let part = (self.wide >> 16) * ((a + b) >> 1);
        let yes = self.code >= part;
        if yes {
            self.code -= part;
            self.wide -= part;
            *odds = [a - (a >> 4), b - (b >> 7)];
        } else {
            self.wide = part;
            *odds = [a + ((65535 - a) >> 4), b + ((65535 - b) >> 7)];
        }
        self.settle();
        yes
    }
    fn plain(&mut self) -> bool {
        self.wide >>= 1;
        let yes = self.code >= self.wide;
        if yes {
            self.code -= self.wide;
        }
        self.settle();
        yes
    }
    fn count(&mut self, odds: &mut [Odds]) -> i32 {
        for (i, odds) in odds[..LONG].iter_mut().enumerate() {
            if !self.bit(odds) {
                return i as i32;
            }
        }
        let mut digits = 0;
        while digits < 24 && self.plain() {
            digits += 1;
        }
        let rest = (0..digits).fold(1, |n, _| n * 2 + self.plain() as i32);
        LONG as i32 - 1 + rest
    }
}

/// What is known about the middle or the side of a note while it is read.
struct Track {
    filled: [Odds; 32],
    moved: [[Odds; 17]; 3],
    sizes: [[Odds; LONG + 1]; LEVELS.len() + 1],
    steps: [i32; EDGES.len() - 1],
    /// The numbers of the last piece without their signs, with room on either side.
    last: [i32; 703],
    /// Half of the last piece of sound, which overlaps with the next.
    tail: [f32; HOP],
}

fn decode(stream: &[u8], long: usize, turn: &Turn) -> Vec<[f32; 2]> {
    let mut r = Reader::new(stream);
    let mut tracks: [Track; 2] = std::array::from_fn(|_| Track {
        filled: [FRESH; 32],
        moved: [[FRESH; 17]; 3],
        sizes: [[FRESH; LONG + 1]; LEVELS.len() + 1],
        steps: [-40; EDGES.len() - 1],
        last: [0; 703],
        tail: [0.; HOP],
    });
    let mut out = vec![[0f32; 2]; long];
    for piece in 0..long / HOP + 2 {
        for (side, t) in tracks.iter_mut().enumerate() {
            let mut at = 1;
            for _ in 0..5 {
                at = at * 2 + r.bit(&mut t.filled[at]) as usize;
            }
            let bands = (at - 32).min(EDGES.len() - 1);
            for step in &mut t.steps[..bands] {
                if r.bit(&mut t.moved[0][0]) {
                    let down = r.bit(&mut t.moved[0][1]);
                    let by = 1 + r.count(&mut t.moved[1 + down as usize]);
                    *step += if down { -by } else { by };
                }
            }
            let mut strengths = [0f32; HOP];
            let mut now = [0i32; 703];
            for b in 0..bands {
                let step = 2f32.powf(t.steps[b] as f32 / 4.);
                for k in EDGES[b]..EDGES[b + 1] {
                    // Loud neighbours make a loud number likely.
                    let near = 2 * now[k + 1] + now[k] + 2 * t.last[k + 2] + t.last[k + 1] + t.last[k + 3];
                    let context = LEVELS.partition_point(|l| *l <= near);
                    let n = r.count(&mut t.sizes[context]);
                    if n > 0 {
                        strengths[k] = if r.plain() { -step } else { step } * n as f32;
                        now[k + 2] = n.min(40);
                    }
                }
            }
            t.last = now;
            let sound = turn.back(&strengths);
            // The first piece begins before the note does.
            for i in 0..HOP {
                let x = sound[i] + t.tail[i];
                t.tail[i] = sound[HOP + i];
                if let Some(o) = (piece * HOP + i).checked_sub(HOP).and_then(|n| out.get_mut(n)) {
                    *o = if side == 0 { [x, x] } else { [o[0] + x, o[1] - x] };
                }
            }
        }
    }
    out
}

/// Turns strengths of frequency back into sound: the inverse of an MDCT. Written out it would be a
/// million multiplications for every 23 ms. A fast Fourier transform of half the size does it in some
/// ten thousand.
struct Turn {
    window: Vec<f32>,
    /// Points on a circle, for the transform itself and for the turn before and after it.
    circle: Vec<[f32; 2]>,
    twist: Vec<[f32; 2]>,
}

const HALF: usize = HOP / 2;

#[inline]
fn times(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

impl Turn {
    fn new() -> Self {
        let at = |angle: f32| [angle.cos(), -angle.sin()];
        Self {
            window: (0..2 * HOP).map(|n| (PI * (n as f32 + 0.5) / (2 * HOP) as f32).sin()).collect(),
            circle: (0..HALF / 2).map(|i| at(2. * PI * i as f32 / HALF as f32)).collect(),
            twist: (0..HALF).map(|i| at(PI * (4 * i + 1) as f32 / (4 * HOP) as f32)).collect(),
        }
    }

    fn back(&self, x: &[f32; HOP]) -> [f32; 2 * HOP] {
        let mut z = [[0f32; 2]; HALF];
        let bits = HALF.trailing_zeros();
        for n in 0..HALF {
            let to = n.reverse_bits() >> (usize::BITS - bits);
            z[to] = times([x[2 * n], x[HOP - 1 - 2 * n]], self.twist[n]);
        }
        let mut size = 1;
        while size < HALF {
            let stride = HALF / (2 * size);
            for part in z.chunks_exact_mut(2 * size) {
                let (low, high) = part.split_at_mut(size);
                for (i, (a, b)) in low.iter_mut().zip(high).enumerate() {
                    let t = times(*b, self.circle[i * stride]);
                    *b = [a[0] - t[0], a[1] - t[1]];
                    *a = [a[0] + t[0], a[1] + t[1]];
                }
            }
            size *= 2;
        }
        let mut u = [0f32; HOP];
        for (k, z) in z.iter().enumerate() {
            let t = times(*z, self.twist[k]);
            u[2 * k] = t[0];
            u[HOP - 1 - 2 * k] = -t[1];
        }
        let scale = (2. / HOP as f32).sqrt();
        std::array::from_fn(|n| {
            let v = if n < HALF {
                u[n + HALF]
            } else if n < 3 * HALF {
                -u[3 * HALF - 1 - n]
            } else {
                -u[n - 3 * HALF]
            };
            v * scale * self.window[n]
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fast_way_back_to_sound_equals_the_slow_one() {
        let mut dice = crate::audio::dsp::Dice::new(5);
        let x: [f32; HOP] = std::array::from_fn(|_| dice.noise());
        let fast = Turn::new().back(&x);
        for n in [0, 1, 300, 511, 512, 1000, 1535, 1536, 2000, 2047] {
            let slow: f64 = (0..HOP)
                .map(|k| x[k] as f64 * (std::f64::consts::PI / HOP as f64 * (n as f64 + 0.5 + HALF as f64) * (k as f64 + 0.5)).cos())
                .sum::<f64>()
                * (2. / HOP as f64).sqrt()
                * (std::f64::consts::PI * (n as f64 + 0.5) / (2 * HOP) as f64).sin();
            assert!((slow - fast[n] as f64).abs() < 1e-3, "{n}: {slow} {}", fast[n]);
        }
    }

    /// The strongest frequency within a semitone of where the note should be.
    fn pitch(note: &Note, wanted: f32) -> f32 {
        let part: Vec<f32> = note.data[4000..].iter().take(32000).map(|x| (x[0] as f32 + x[1] as f32) / 65536.).collect();
        let strength = |hz: f32| {
            let w = 2. * PI * hz / RATE;
            let (mut re, mut im) = (0., 0.);
            for (i, x) in part.iter().enumerate() {
                let fade = (PI * i as f32 / part.len() as f32).sin();
                let (s, c) = (w * i as f32).sin_cos();
                re += x * c * fade;
                im += x * s * fade;
            }
            re * re + im * im
        };
        let cents = (-60..=60).step_by(2).map(|c| c as f32);
        cents.map(|c| (strength(wanted * 2f32.powf(c / 1200.)), c)).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1
    }

    #[test]
    fn the_piano_is_in_tune_and_no_key_sticks_out() {
        let notes = ready();
        assert_eq!(notes.len(), 66);
        for n in notes {
            assert!(n.data.iter().flatten().all(|x| x.abs() < 32700), "{} is cut off", n.key);
            // Silent where it begins and ends.
            assert!(n.data[0] == [0, 0] && n.data[n.data.len() - 1].iter().all(|x| x.abs() < 20), "{} clicks", n.key);
            if n.touch == 1 && (40..=88).contains(&n.key) {
                let off = pitch(n, 440. * 2f32.powf((n.key as f32 - 69.) / 12.)) + 1200. * n.tune.log2();
                assert!(off.abs() < 14., "key {} is {off} cents out of tune", n.key);
            }
        }
    }
}

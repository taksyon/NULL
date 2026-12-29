//! Small signal-processing parts shared by the rest of the audio code.
//!
//! A sound here is a list of numbers, 44,100 per second, giving the position of
//! the speaker cone from -1 to 1. A *filter* changes tone by making each output
//! depend on what came before it.

/// Output samples per second for each ear.
pub const RATE: f32 = 44100.;

/// Most frames (left and right pairs) handled between decisions: 1.5 ms.
/// Long enough that per-block maths is cheap, short enough to feel immediate.
pub const BLOCK: usize = 64;

/// The simplest useful low-pass filter. Each sample, the output moves a fixed
/// fraction `k` of the way towards the input. Slow swings get through because the
/// output keeps up with them. Fast wiggles average out. The result is the same
/// sound with its brightness removed, like music heard through a wall.
#[derive(Clone, Copy, Default)]
pub struct OnePole(f32);

impl OnePole {
    /// Keep what is below the cutoff. Get `k` from [`cutoff`].
    #[inline]
    pub fn low(&mut self, input: f32, k: f32) -> f32 {
        self.0 += k * (input - self.0);
        self.0
    }
    /// Keep what is above the cutoff: the input minus its own low part.
    #[inline]
    pub fn high(&mut self, input: f32, k: f32) -> f32 {
        input - self.low(input, k)
    }
}

/// Convert a cutoff frequency in Hz to the fraction used by [`OnePole`].
pub fn cutoff(hz: f32) -> f32 {
    1. - (-std::f32::consts::TAU * hz / RATE).exp()
}

/// A resonant filter that can also pick out a band, used for wind and synths.
/// This is the "state variable" design with the trapezoidal update from Andrew
/// Simper's published notes. Unlike the textbook version it stays stable when
/// the frequency is swept quickly.
#[derive(Clone, Copy, Default)]
pub struct Svf {
    low: f32,
    band: f32,
}

/// Coefficients for [`Svf`], worked out once per block and reused.
#[derive(Clone, Copy)]
pub struct Tune {
    k: f32,
    a1: f32,
    a2: f32,
    a3: f32,
}

impl Tune {
    /// `resonance` 0.7 is flat. Higher values ring at the chosen frequency.
    pub fn new(hz: f32, resonance: f32) -> Self {
        let g = (std::f32::consts::PI * hz.min(RATE * 0.45) / RATE).tan();
        let k = 1. / resonance;
        let a1 = 1. / (1. + g * (g + k));
        let a2 = g * a1;
        Self {
            k,
            a1,
            a2,
            a3: g * a2,
        }
    }
}

impl Svf {
    /// Returns the low-passed and band-passed signals.
    #[inline]
    pub fn run(&mut self, input: f32, t: &Tune) -> (f32, f32) {
        let v3 = input - self.low;
        let band = t.a1 * self.band + t.a2 * v3;
        let low = self.low + t.a2 * self.band + t.a3 * v3;
        self.band = 2. * band - self.band;
        self.low = 2. * low - self.low;
        (low, band * t.k)
    }
}

/// A setting that slides to its target instead of jumping.
///
/// Call [`Glide::aim`] once per block with the wanted value, then
/// [`Glide::next`] once per frame. Each block covers part of the remaining
/// distance in a straight line, so the value has no steps for the ear to catch.
#[derive(Clone, Copy, Default)]
pub struct Glide {
    /// The value right now.
    now: f32,
    /// How much it changes each frame during the present block.
    step: f32,
}

impl Glide {
    /// Start already at a value, for sounds that begin there.
    pub fn at(value: f32) -> Self {
        Self {
            now: value,
            step: 0.,
        }
    }
    /// Head towards `target` for the next `frames`. After `seconds` about two
    /// thirds of the distance has been covered.
    pub fn aim(&mut self, target: f32, seconds: f32, frames: usize) {
        let share = 1. - (-(frames as f32) / (seconds * RATE)).exp();
        self.step = (target - self.now) * share / frames as f32;
    }
    /// Move one frame closer and return the new value.
    #[inline]
    pub fn next(&mut self) -> f32 {
        self.now += self.step;
        self.now
    }
    /// The present value, without moving.
    pub fn value(&self) -> f32 {
        self.now
    }
    /// Where it will be after this many frames at the present rate.
    pub fn ahead(&self, frames: usize) -> f32 {
        self.now + self.step * frames as f32
    }
    /// True when this and its destination are both too quiet to matter.
    pub fn silent(&self) -> bool {
        self.now.abs() < 1e-5 && self.step.abs() < 1e-8
    }
}

/// Fast repeatable random numbers. Seeded, so tests hear the same thing twice.
#[derive(Clone, Copy)]
pub struct Dice(u32);

impl Dice {
    /// The seed is made odd because this generator gets stuck on zero.
    pub fn new(seed: u32) -> Self {
        Self(seed | 1)
    }
    /// White noise: every sample independent, from -1 to 1. Filtered, it becomes
    /// wind, rain, breath, or a cymbal.
    #[inline]
    pub fn noise(&mut self) -> f32 {
        // xorshift32: three shifts scramble the bits well enough for audio.
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as i32 as f32 * (1. / 2147483648.)
    }
    /// A random number between two limits.
    pub fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * (self.noise() * 0.5 + 0.5)
    }
    /// A random whole number from 0 up to, but not including, `count`.
    pub fn pick(&mut self, count: usize) -> usize {
        self.noise();
        self.0 as usize % count.max(1)
    }
}

/// Ease from 0 to 1 as `x` goes from `a` to `b`, with no corner at either end.
pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Leave quiet samples alone and bend loud ones so they never pass 1. Speakers
/// can't exceed full scale, and chopping the tops off flat sounds harsh.
#[inline]
pub fn soften(x: f32) -> f32 {
    let excess = x.abs() - 0.8;
    if excess > 0. {
        x.signum() * (0.8 + excess / (1. + 5. * excess))
    } else {
        x
    }
}

//! Echoes of the space the player is standing in.
//!
//! In a room, sound bounces between the walls and arrives thousands of times
//! over, a little quieter and duller each time. Simulating every bounce is
//! wasteful, and the ear can't separate them anyway. This is a *feedback delay
//! network*: eight delay lines of different lengths whose outputs are blended and
//! fed back into all eight. A single click soon becomes a dense, fading wash.
use super::dsp::{cutoff, Glide, OnePole, BLOCK, RATE};

/// Delay lines in the network.
const LINES: usize = 8;
/// Buffer length per line. A power of two makes wrapping a cheap bit mask.
const SPAN: usize = 4096;
/// Delays in samples, 23 to 66 ms. Prime numbers share no common rhythm, so the
/// echoes never pile up into an audible beat or a metallic note.
const LENGTHS: [usize; LINES] = [1013, 1151, 1327, 1559, 1801, 2099, 2473, 2909];

/// The echoes still travelling round the room.
pub struct Reverb {
    /// The eight delay lines, stored side by side and written round and round.
    lines: Box<[[f32; LINES]]>,
    /// A plain delay ahead of the network: the gap before the first reflection.
    early: Box<[[f32; 2]]>,
    /// Frames written so far. Both buffers wrap it to find their newest slot.
    write: usize,
    /// Low-pass on each line, so that every trip dulls the sound a little.
    damping: [OnePole; LINES],
    /// Seconds for the tail to fade by 60 dB, which is effectively silence.
    decay: Glide,
    /// Volume of the room's tail.
    wet: Glide,
    /// Volume of the late echo off buildings, used outdoors.
    slap: Glide,
}

impl Default for Reverb {
    fn default() -> Self {
        Self {
            lines: vec![[0.; LINES]; SPAN].into(),
            early: vec![[0.; 2]; SPAN * 4].into(),
            write: 0,
            damping: [OnePole::default(); LINES],
            decay: Glide::at(0.4),
            wet: Glide::at(0.),
            slap: Glide::at(0.),
        }
    }
}

impl Reverb {
    /// Add the echoes of `input` to `out`.
    ///
    /// `room` runs from 0 (open air or a closet) to 1 (a great hall). `open` is
    /// 1 out on the street, where the only reflection is a late slap off the
    /// buildings across the road.
    pub fn mix(&mut self, input: &[[f32; 2]], out: &mut [[f32; 2]], room: f32, open: f32) {
        let frames = out.len();
        debug_assert!(frames <= BLOCK);
        let room = room.clamp(0., 1.);
        self.decay.aim(0.3 + 3.4 * room * room.sqrt(), 0.3, frames);
        self.wet
            .aim((0.16 + 0.3 * room) * (1. - 0.75 * open), 0.2, frames);
        self.slap.aim(0.2 * open, 0.2, frames);
        // Each line loses just enough per pass that all eight die away together,
        // however often sound travels around them.
        let seconds = self.decay.value();
        let keep: [f32; LINES] =
            std::array::from_fn(|i| 10f32.powf(-3. * LENGTHS[i] as f32 / (seconds * RATE)));
        // Air and soft surfaces absorb treble first.
        let dull = cutoff(5200. - 1700. * room);
        for (sample, out) in input.iter().zip(out) {
            let at = self.write;
            let wrap = self.early.len() - 1;
            self.early[at & wrap] = *sample;
            let [left, right] = self.early[at.wrapping_sub(420) & wrap];
            let mut taps = [0.; LINES];
            for (i, tap) in taps.iter_mut().enumerate() {
                let delayed = self.lines[at.wrapping_sub(LENGTHS[i]) & (SPAN - 1)][i];
                *tap = self.damping[i].low(delayed, dull) * keep[i];
            }
            // The blend: take a share of the total from every line. This
            // "Householder" mix is cheap and neither adds nor loses energy, so
            // the decay time above is the only thing that sets the tail.
            let share = taps.iter().sum::<f32>() * (2. / LINES as f32);
            let slot = &mut self.lines[at & (SPAN - 1)];
            for (i, tap) in taps.iter().enumerate() {
                let feed = if i % 2 == 0 { left } else { right };
                // The tiny constant keeps a fading tail out of the range of
                // "denormal" numbers, which processors handle very slowly.
                slot[i] = feed * 0.5 + tap - share + 1e-18;
            }
            let wet = self.wet.next();
            let slap = self.slap.next();
            let far = self.early[at.wrapping_sub(5733) & wrap];
            let farther = self.early[at.wrapping_sub(8379) & wrap];
            // Alternating signs make the two ears hear different tails, which is
            // what gives a room width.
            out[0] +=
                (taps[0] - taps[2] + taps[4] - taps[6]) * wet + (far[0] + farther[1] * 0.6) * slap;
            out[1] +=
                (taps[1] - taps[3] + taps[5] - taps[7]) * wet + (far[1] + farther[0] * 0.6) * slap;
            self.write = at.wrapping_add(1);
        }
    }
}

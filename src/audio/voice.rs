//! One playing recording, and how it is placed around the listener.
//!
//! The ear judges direction from small differences between left and right, and
//! this file recreates four of them: the far ear hears a sound quieter, duller
//! (the head blocks high notes), and slightly later. Sounds from behind are a
//! little duller in both ears. Distance and walls also take away brightness.
use super::bank::{between, Clip};
use super::dsp::{cutoff, Glide, OnePole, BLOCK, RATE};
use super::{Listener, V};

/// How a sound sits in the world, fixed when it starts.
#[derive(Clone, Copy)]
pub struct Placement {
    /// World position in metres, or `None` to play centred in both ears.
    pub at: Option<V>,
    /// Loudness beside the source.
    pub gain: f32,
    /// Metres at which the sound has dropped to half volume.
    pub reach: f32,
    /// How much is passed to the reverb. Dry sounds feel close and in hand.
    pub send: f32,
    /// 0 for a clear path, 1 for fully behind walls.
    pub muffle: f32,
}

/// Where a sound lands at each ear, given where the listener is right now.
pub struct Hearing {
    /// Volume for left and right.
    pub gain: [f32; 2],
    /// Low-pass cutoff in Hz for left and right.
    pub tone: [f32; 2],
    /// Arrival delay in output frames for left and right.
    pub delay: [f32; 2],
}

/// Work out what each ear receives. Shared by one-shot voices and hums.
pub fn hear(place: &Placement, listener: &Listener) -> Hearing {
    let Some(at) = place.at else {
        return Hearing {
            gain: [place.gain; 2],
            tone: [19000. * (300f32 / 19000.).powf(place.muffle); 2],
            delay: [0.; 2],
        };
    };
    let offset = at - listener.ear;
    let distance = offset.len();
    let right = V(listener.yaw.cos(), 0., listener.yaw.sin());
    let forward = V(right.2, 0., -right.0);
    let flat = offset.flat().unit();
    // Close sources surround the head. Without this, stepping past a speaker
    // would throw its sound from one ear to the other.
    let certainty = (offset.flat().len() / 1.2).min(1.);
    let side = flat.dot(right) * certainty;
    let behind = (-flat.dot(forward)).max(0.) * certainty;
    // Halve at `reach`, then fade to nothing at twelve times that, so distant
    // sounds leave the mix completely instead of lingering as faint noise.
    let falloff = (1. / (1. + distance / place.reach))
        * (1.5 * (1. - distance / (place.reach * 12.))).clamp(0., 1.);
    let gain = place.gain * falloff * (1. - 0.55 * place.muffle);
    // Hearing works in ratios, so the cutoff is scaled rather than subtracted.
    let tone = 19000.
        * (300f32 / 19000.).powf(place.muffle)
        * (-distance / 70.).exp()
        * (1. - 0.35 * behind);
    let ear = |sign: f32| {
        // Positive when this ear faces away from the source.
        let shadow = (-sign * side).max(0.);
        (
            gain * (1. + 0.88 * sign * side).max(0.).sqrt(),
            tone * (1. - 0.72 * shadow),
            // Sound needs about 0.65 ms to travel around the head.
            shadow * 0.00065 * RATE,
        )
    };
    let (left, right) = (ear(-1.), ear(1.));
    Hearing {
        gain: [left.0, right.0],
        tone: [left.1, right.1],
        delay: [left.2, right.2],
    }
}

/// One ear's running state for one voice.
#[derive(Clone, Copy, Default)]
struct Ear {
    /// Volume, sliding so that movement never clicks.
    gain: Glide,
    /// Lateness in output frames. It slides too, or turning would crackle.
    delay: Glide,
    /// Low-pass that dulls the sound for distance, walls and the head.
    filter: OnePole,
}

/// A recording being played.
pub struct Voice {
    clip: Clip,
    /// Playhead in source samples.
    position: f32,
    /// Pitch variation chosen at the start. 1 is as recorded.
    pitch: f32,
    place: Placement,
    ears: [Ear; 2],
    /// Name of the family it came from.
    pub family: &'static str,
    /// Set when the voice has been cut short to make room for others.
    pub dying: bool,
}

impl Voice {
    /// Begin at the right volume for where the listener is. Fading in from zero
    /// would soften the sharp start that makes a hit or a shot feel immediate.
    /// `late` seconds pass before it begins ([`super::cues::Shot::late`]).
    pub fn new(family: &'static str, clip: Clip, pitch: f32, late: f32, place: Placement, listener: &Listener) -> Self {
        let heard = hear(&place, listener);
        let ear = |i: usize| Ear {
            gain: Glide::at(heard.gain[i]),
            delay: Glide::at(heard.delay[i]),
            filter: OnePole::default(),
        };
        Self {
            clip,
            // Before the first sample there is silence ([`Clip::read`]).
            position: -late * RATE * clip.speed,
            pitch,
            place,
            ears: [ear(0), ear(1)],
            family,
            dying: false,
        }
    }

    /// Add this voice to the output and to the reverb input. `pace` stretches
    /// world sounds while Overclock runs. Returns false once it has finished.
    pub fn mix(
        &mut self,
        out: &mut [[f32; 2]],
        echo: &mut [[f32; 2]],
        listener: &Listener,
        pace: f32,
    ) -> bool {
        debug_assert!(out.len() <= BLOCK);
        // Recomputed every block, so turning the head moves the sound.
        let heard = hear(&self.place, listener);
        let mut tone = [0.; 2];
        for (i, ear) in self.ears.iter_mut().enumerate() {
            let target = if self.dying { 0. } else { heard.gain[i] };
            ear.gain
                .aim(target, if self.dying { 0.004 } else { 0.03 }, out.len());
            ear.delay.aim(heard.delay[i], 0.05, out.len());
            tone[i] = cutoff(heard.tone[i]);
        }
        // The player's own body isn't slowed by Overclock. The world is.
        let pace = if self.place.at.is_some() { pace } else { 1. };
        let speed = self.clip.speed * self.pitch * pace;
        // Nearly every block lies wholly inside the clip. Taking just the stretch
        // it needs lets the loop skip checking for the start and end each time.
        let frames = out.len();
        let latest = self.ears.iter().fold(0f32, |most, ear| {
            most.max(ear.delay.value()).max(ear.delay.ahead(frames))
        });
        let first = self.position - latest * speed;
        let base = first.max(0.) as usize;
        let end = (self.position + speed * frames as f32) as usize + 2;
        let inside = self.clip.data.get(base..end).filter(|_| first >= 0.);
        let send = self.place.send;
        // Both ears advance together: the processor can work on them in parallel.
        let mut ears = self.ears;
        for (n, (frame, echo)) in out.iter_mut().zip(echo.iter_mut()).enumerate() {
            let position = self.position + n as f32 * speed;
            let mut raw = [0f32; 2];
            for i in 0..2 {
                let late = position - ears[i].delay.next() * speed;
                raw[i] = match inside {
                    Some(part) => between(part, late - base as f32),
                    None => self.clip.read(late),
                };
            }
            for i in 0..2 {
                let sample = ears[i].filter.low(raw[i], tone[i]) * ears[i].gain.next();
                frame[i] += sample;
                echo[i] += sample * send;
            }
        }
        self.ears = ears;
        self.position += speed * out.len() as f32;
        // Allow the later ear and the filter a moment to finish the tail.
        let finished = self.position > self.clip.data.len() as f32 + 200.;
        !(finished || self.dying && self.loudness() < 1e-4)
    }

    /// Present volume, used to choose which voice to drop when there are many.
    pub fn loudness(&self) -> f32 {
        self.ears[0].gain.value().max(self.ears[1].gain.value())
    }
}

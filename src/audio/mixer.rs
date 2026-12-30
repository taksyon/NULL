//! Brings every source together and shapes the final output.
use super::arcing::Arcing;
use super::bank::{bank, Clip};
use super::beds::Beds;
use super::cues::{groan, shots, Shot};
use super::dsp::{cutoff, soften, Dice, Glide, OnePole, BLOCK, RATE};
use super::far::Far;
use super::reverb::Reverb;
use super::piano::{Piano, Touch};
use super::rush::Rush;
use super::shimmer::Shimmer;
use super::winch::Winch;
use super::score::Score;
use super::voice::{Placement, Voice};
use super::{Ambience, Cue, Floor, Listener};
use std::collections::BTreeMap;

/// Voices allowed before the quietest is faded out to make room.
const VOICES: usize = 32;
/// Hard limit, counting voices that are already fading out.
const CEILING: usize = 48;

/// A Glitch: the tearing stops after so many seconds, and the world stays silent
/// until the picture is back or, at the latest, until the second number.
const TORN: (f32, f32) = (0.148, 0.21);
/// How many steps in a duct make the sheet creak: one in this many.
const CREAKS: usize = 9;

/// Samples kept for the Blackout shimmer, about 23 ms.
const WAVER: usize = 1024;

/// Everything that is sounding, and the settings applied to the total.
///
/// Signal path: beds and voices make the world, which feeds the reverb. World and
/// score then get their separate volumes, pass through the Blackout effect if it
/// is on, and end at the automatic volume control.
pub struct Mixer {
    voices: Vec<Voice>,
    /// Variant lists by family name, with the one used last.
    families: BTreeMap<&'static str, (Vec<Clip>, usize)>,
    dice: Dice,
    beds: Beds,
    /// The city streets away, the arc of the launcher, and the wind of a fall.
    far: Far,
    arcing: Arcing,
    rush: Rush,
    winch: Winch,
    shimmer: Shimmer,
    pub(super) piano: Piano,
    reverb: Reverb,
    score: Score,

    /// Volume of everything spoken, compared to other effects. Lines take it when
    /// they start.
    pub speech: f32,
    /// Player volume settings, and how far the effects are turned down in menus.
    effects: Glide,
    music: Glide,
    duck: Glide,
    /// Seconds since a Glitch began, while the player is between two places.
    torn: Option<f32>,
    /// Volume of the whole world, music included: 1, or 0 in that short silence.
    world: Glide,
    /// Playback speed of the world: 1 normally, lower during Overclock.
    pace: Glide,
    /// How far into Blackout's underwater sound, 0..1.
    veil: Glide,
    /// Low-pass for that sound, one per ear.
    veil_filter: [OnePole; 2],
    /// The last [`WAVER`] frames of output, written round and round.
    waver: Box<[[f32; 2]; WAVER]>,
    /// Where in `waver` the newest frame is.
    waver_at: usize,
    /// Position in the slow sway of the shimmer, 0..1.
    waver_phase: f32,
    /// Present level of the automatic volume control. 1 leaves sound untouched.
    pub(super) pressure: f32,
}

impl Default for Mixer {
    fn default() -> Self {
        Self {
            voices: Vec::with_capacity(CEILING),
            families: BTreeMap::new(),
            dice: Dice::new(0x0bad_cafe),
            beds: Beds::default(),
            far: Far::default(),
            arcing: Arcing::default(),
            rush: Rush::default(),
            winch: Winch::default(),
            shimmer: Shimmer::default(),
            piano: Piano::default(),
            reverb: Reverb::default(),
            score: Score::default(),
            speech: 1.,
            effects: Glide::default(),
            music: Glide::default(),
            duck: Glide::at(1.),
            torn: None,
            world: Glide::at(1.),
            pace: Glide::at(1.),
            veil: Glide::default(),
            veil_filter: Default::default(),
            waver: vec![[0.; 2]; WAVER].into_boxed_slice().try_into().unwrap(),
            waver_at: 0,
            waver_phase: 0.,
            pressure: 1.,
        }
    }
}

impl Mixer {
    /// Every start of the game is an evening of its own. Without this the same siren
    /// passes at the same second each time, and whoever starts the game often learns it by
    /// heart. Tests leave it out, because they want to hear the same thing twice.
    pub fn shuffle(&mut self, seed: u32) {
        let mut dice = Dice::new(seed.wrapping_mul(0x9e37_79b9));
        let mut next = || Dice::new((dice.range(0., 1.) * u32::MAX as f32) as u32);
        self.dice = next();
        self.beds.shuffle(next());
        self.far.shuffle(next());
    }
    /// Start the sound for a cue. `muffle` is 0 for a clear path from the source
    /// to the listener and 1 when it is fully behind walls.
    pub fn play(&mut self, cue: Cue, listener: &Listener, muffle: f32) {
        if let Cue::Hush(line) = cue {
            for voice in self.voices.iter_mut().filter(|v| v.family == line) {
                voice.dying = true;
            }
        }
        match cue {
            Cue::Piano(at, touch) => {
                (self.piano.place, self.piano.muffle) = (at, muffle.clamp(0., 1.));
                self.piano.touch(touch);
            }
            Cue::Glitch => self.torn = Some(0.),
            // The scraps of the way there end where the new place begins.
            Cue::Rift => {
                self.torn = None;
                for voice in self.voices.iter_mut().filter(|v| v.family == "glitch") {
                    voice.dying = true;
                }
            }
            Cue::Step(Floor::Duct, loud) if self.dice.pick(CREAKS) == 0 => {
                self.start(groan(loud), None, listener, 0.);
            }
            _ => {}
        }
        let spoken = matches!(cue, Cue::Say(..) | Cue::Bark(..));
        for mut shot in shots(cue).into_iter().flatten() {
            if spoken || shot.family == "pa" {
                shot.gain *= self.speech;
            }
            self.start(shot, cue.at(), listener, muffle.clamp(0., 1.));
        }
    }

    /// Turn one line of the cue table into a playing voice: choose a recording
    /// that differs from last time, and make room if too much is playing.
    fn start(&mut self, shot: Shot, at: Option<super::V>, listener: &Listener, muffle: f32) {
        let (clips, last) = self
            .families
            .entry(shot.family)
            .or_insert_with(|| (bank().variants(shot.family), usize::MAX));
        // Choose among the variants other than the last one played.
        let mut choice = shot.variant.unwrap_or_else(|| {
            let others = clips.len() - usize::from(*last < clips.len() && clips.len() > 1);
            let pick = self.dice.pick(others);
            pick + usize::from(others < clips.len() && pick >= *last)
        });
        choice = choice.min(clips.len() - 1);
        *last = choice;
        let clip = clips[choice];

        if self.voices.len() >= CEILING {
            return;
        }
        if self.voices.iter().filter(|v| !v.dying).count() >= VOICES {
            let quietest = self
                .voices
                .iter_mut()
                .filter(|v| !v.dying)
                .min_by(|a, b| a.loudness().total_cmp(&b.loudness()));
            if let Some(voice) = quietest {
                voice.dying = true;
            }
        }
        let place = Placement {
            at,
            gain: shot.gain,
            reach: shot.reach,
            send: shot.send,
            muffle,
        };
        let pitch = shot.pitch * (1. + shot.vary * self.dice.noise());
        self.voices.push(Voice::new(shot.family, clip, pitch, shot.late, place, listener));
    }

    /// True while any one-shot sound is still playing. The ambience and score
    /// run regardless, so call [`Mixer::mix`] every frame whatever this says.
    #[cfg(test)]
    pub fn active(&self) -> bool {
        !self.voices.is_empty()
    }

    /// Wait until the background thread has finished the score. The game never
    /// does this, but a test that listens for music has to.
    #[cfg(test)]
    pub fn wait_for_score(&self) {
        self.score.wait();
    }
    /// How many one-shot sounds are playing, for the tests.
    #[cfg(test)]
    pub fn voice_count(&self) -> usize {
        self.voices.len()
    }

    /// Fill `stereo` (left and right interleaved) with the next stretch of sound.
    /// `effects` and `music` are the player's volume settings from 0 to 1.
    pub fn mix(&mut self, stereo: &mut [f32], effects: f32, music: f32, scene: &Ambience) {
        for block in stereo.chunks_mut(BLOCK * 2) {
            self.block(block, effects, music, scene);
        }
    }

    /// Mix one block of at most [`BLOCK`] frames.
    fn block(&mut self, stereo: &mut [f32], effects: f32, music: f32, scene: &Ambience) {
        let frames = stereo.len() / 2;
        let listener = Listener {
            ear: scene.ear,
            yaw: scene.yaw,
        };
        let playing = scene.piano == Some(true);
        // A menu, a loaded game, the end of the mission: whatever takes the player away lets go of
        // the keys as well.
        if !playing {
            self.piano.touch(Touch::Off);
        }
        self.effects.aim(effects.clamp(0., 1.), 0.04, frames);
        // Two tunes at once are none. But whoever is being hunted has to hear that in the music.
        let aside = 1. - 0.88 * scene.tuned.clamp(0., 1.) * (1. - scene.tension * 2.5).clamp(0., 1.);
        self.music.aim(
            music.clamp(0., 1.) * if scene.paused { 0.55 } else { 1. } * if playing { 0.06 } else { aside },
            if playing || scene.tuned > 0. { 0.5 } else { 0.15 },
            frames,
        );
        self.duck
            .aim(if scene.paused { 0.3 } else { 1. }, 0.15, frames);
        // Between two places there is nothing to hear. It ends abruptly and comes
        // back even faster, both just slowly enough not to click.
        self.torn = self
            .torn
            .map(|t| t + frames as f32 / RATE)
            .filter(|t| *t < TORN.1);
        let gone = self.torn.is_some_and(|t| t > TORN.0);
        self.world.aim(if gone { 0. } else { 1. }, 0.003, frames);
        self.pace
            .aim(if scene.slow { 0.5 } else { 1. }, 0.12, frames);
        self.veil
            .aim(if scene.cloaked { 1. } else { 0. }, 0.12, frames);
        let pace = self.pace.value();

        // World sounds, dry, plus what they send towards the walls.
        let mut world = [[0f32; 2]; BLOCK];
        let mut echo = [[0f32; 2]; BLOCK];
        let (world, echo) = (&mut world[..frames], &mut echo[..frames]);
        if let Some((shot, muffle)) = self.beds.events(scene, frames) {
            self.start(shot, None, &listener, muffle);
        }
        self.beds.mix(world, echo, scene, pace);
        self.far.mix(world, echo, scene, pace);
        self.arcing.mix(world, echo, scene);
        self.rush.mix(world, scene, pace);
        self.winch.mix(world, echo, scene, pace);
        self.shimmer.mix(world, echo, scene);
        self.piano.mix(world, echo, &listener, scene.piano.is_some());
        self.voices
            .retain_mut(|voice| voice.mix(world, echo, &listener, pace));
        let open = (1. - scene.indoors.clamp(0., 1.)) * (1. - scene.underground.clamp(0., 1.));
        self.reverb.mix(echo, world, scene.room, open);

        // The score, on its own volume.
        let mut score = [[0f32; 2]; BLOCK];
        let score = &mut score[..frames];
        self.score.mix(score, scene, pace);

        self.waver_phase = (self.waver_phase + 0.23 * frames as f32 / RATE).fract();
        let sway = (std::f32::consts::TAU * self.waver_phase).sin();
        let veil_tone = cutoff(1100. + 250. * sway);
        for ((out, world), score) in stereo.chunks_exact_mut(2).zip(world).zip(score) {
            let there = self.world.next();
            let volume = self.effects.next() * self.duck.next() * there;
            let music = self.music.next() * (0.25 + 0.75 * there);
            let veil = self.veil.next();
            let mut frame = [0; 2].map(|_: i32| 0f32);
            for i in 0..2 {
                frame[i] = world[i] * volume + score[i] * music;
            }
            // Blackout. A copy delayed by a slowly changing few milliseconds is
            // added back in. The two cancel at some pitches and reinforce others,
            // and the pattern drifts, giving a watery shimmer. A low-pass then
            // pushes everything behind glass.
            self.waver_at = (self.waver_at + 1) % WAVER;
            self.waver[self.waver_at] = frame;
            if veil > 1e-4 {
                for i in 0..2 {
                    let delay = 330. + 210. * if i == 0 { sway } else { -sway };
                    let back = self.waver_at as f32 + WAVER as f32 - delay;
                    let k = back as usize;
                    let part = back.fract();
                    let old = self.waver[k % WAVER][i] * (1. - part)
                        + self.waver[(k + 1) % WAVER][i] * part;
                    let wet = self.veil_filter[i].low(frame[i] + old * 0.7, veil_tone);
                    frame[i] += (wet - frame[i]) * veil * 0.88;
                }
            }
            // Automatic volume control. When the total nears full scale, turn it
            // down within a millisecond and recover over a fifth of a second, so
            // an explosion pushes the rest back instead of distorting.
            let peak = frame[0].abs().max(frame[1].abs());
            let wanted = if peak > 0.82 { 0.82 / peak } else { 1. };
            let speed = if wanted < self.pressure { 0.04 } else { 0.0001 };
            self.pressure += (wanted - self.pressure) * speed;
            for (out, sample) in out.iter_mut().zip(frame) {
                *out = soften(sample * self.pressure);
            }
        }
    }
}

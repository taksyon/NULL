//! Keeps the sound card fed from a thread of its own.
//!
//! The sound card plays whatever is queued and falls silent the moment it runs
//! dry. If mixing happened in the game loop, any slow frame would be heard as a
//! gap. Here the game only posts a short note each frame saying what happened,
//! and this thread mixes on its own schedule using the latest news.
use super::dsp::BLOCK;
use super::{Ambience, Cue, Listener, Mixer};
use std::sync::mpsc::{channel, Sender, TryRecvError};
use std::thread::JoinHandle;
use std::time::Duration;

// SDL is already linked by the renderer. These are the three calls needed here.
// Sizes are in bytes, and a stereo frame of floats takes eight.
extern "C" {
    fn SDL_GetQueuedAudioSize(device: u32) -> u32;
    fn SDL_QueueAudio(device: u32, data: *const f32, len: u32) -> i32;
    fn SDL_CloseAudioDevice(device: u32);
}

/// What happened during one game frame.
#[derive(Default)]
pub struct Frame {
    /// New sounds, each with how much of it walls block, 0..1.
    pub cues: Vec<(Cue, f32)>,
    /// Effects volume, 0..1.
    pub effects: f32,
    /// Volume of everything spoken, 0..1.
    pub voices: f32,
    /// Music volume, 0..1.
    pub music: f32,
    /// The surroundings at the end of the frame, including where the player is.
    pub scene: Ambience,
}

/// Frames to keep queued on the card, about 35 ms. Lower is more immediate,
/// higher is safer against gaps.
const QUEUE: usize = 1536;
/// The same while the player sits at the piano, 15 ms: there a finger expects its note at once.
const PRESTO: usize = 640;

/// The game's handle on the audio thread.
pub struct Speaker {
    /// `None` only while shutting down. Dropping it tells the thread to stop.
    sender: Option<Sender<Frame>>,
    /// Kept so that shutdown can wait for the device to be closed.
    thread: Option<JoinHandle<()>>,
}

impl Speaker {
    /// Take over an open SDL device that expects 44.1 kHz stereo floats. It is
    /// closed when the speaker is dropped.
    pub fn new(device: u32) -> Self {
        let (sender, inbox) = channel::<Frame>();
        let thread = std::thread::spawn(move || {
            let mut mixer = Mixer::default();
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
            mixer.shuffle(now.map_or(1, |t| t.as_millis() as u32));
            let mut now = Frame::default();
            let mut block = [0f32; BLOCK * 4 * 2];
            loop {
                // Read every waiting note. Only the newest description of the
                // surroundings matters, but no cue may be skipped.
                loop {
                    match inbox.try_recv() {
                        Ok(frame) => {
                            let listener = Listener {
                                ear: frame.scene.ear,
                                yaw: frame.scene.yaw,
                            };
                            mixer.speech = frame.voices;
                            for &(cue, muffle) in &frame.cues {
                                mixer.play(cue, &listener, muffle);
                            }
                            now = frame;
                        }
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => {
                            // SAFETY: this thread is the device's only user.
                            unsafe { SDL_CloseAudioDevice(device) };
                            return;
                        }
                    }
                }
                // SAFETY: SDL's queue functions may be called from any thread,
                // and SDL copies the samples before returning.
                let queued = unsafe { SDL_GetQueuedAudioSize(device) } as usize / 8;
                if queued >= if now.scene.piano == Some(true) { PRESTO } else { QUEUE } {
                    std::thread::sleep(Duration::from_millis(3));
                    continue;
                }
                mixer.mix(&mut block, now.effects, now.music, &now.scene);
                let bytes = std::mem::size_of_val(&block) as u32;
                if unsafe { SDL_QueueAudio(device, block.as_ptr(), bytes) } != 0 {
                    // The device has gone, for example unplugged headphones.
                    std::thread::sleep(Duration::from_millis(250));
                }
            }
        });
        Self {
            sender: Some(sender),
            thread: Some(thread),
        }
    }

    /// Report one game frame. Never blocks.
    pub fn send(&self, frame: Frame) {
        if let Some(sender) = &self.sender {
            // An error means the audio thread has stopped. The game carries on.
            let _ = sender.send(frame);
        }
    }
}

impl Drop for Speaker {
    /// Hang up, then wait for the thread to close the device. SDL must not shut
    /// down while it is still in use.
    fn drop(&mut self) {
        self.sender = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

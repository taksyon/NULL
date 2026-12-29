//! The recordings, built into the executable.
//!
//! `tools/pack_sounds.py` bakes every clip into `assets/sfx/bank.bin` and
//! documents the layout. `tools/pack_speech.py` does the same for spoken lines. This file unpacks it once, the first time it is needed.
use std::collections::BTreeMap;
use std::sync::OnceLock;

use super::dsp::RATE;

/// One recording. Cheap to copy: it only points into the shared bank.
#[derive(Clone, Copy)]
pub struct Clip {
    /// Signed 16-bit mono samples.
    pub data: &'static [i16],
    /// Source samples to advance per output frame at normal pitch. Distant or
    /// narrow-band sounds are stored at a lower rate to save space.
    pub speed: f32,
}

impl Clip {
    /// Read between two samples by drawing a straight line, which lets a clip
    /// play at any pitch. Positions outside the clip are silent.
    #[inline]
    pub fn read(&self, position: f32) -> f32 {
        if position < 0. {
            0.
        } else {
            between(self.data, position)
        }
    }
}

/// The value of a waveform between two samples, or 0 past its end. `position`
/// must not be negative.
#[inline]
pub fn between(data: &[i16], position: f32) -> f32 {
    let k = position as u32 as usize;
    match data.get(k..k + 2) {
        Some(&[a, b]) => (a as f32 + (b as f32 - a as f32) * (position - k as f32)) * (1. / 32768.),
        _ => 0.,
    }
}

/// Every recording, found by names such as `step_stone_2`.
pub struct Bank {
    clips: BTreeMap<&'static str, Clip>,
}

impl Bank {
    /// Read the table at the front of the file and check that every clip it lists
    /// really lies inside the file. Bad data is an error here, not a crash later.
    fn load(bytes: &'static [u8]) -> Result<Self, &'static str> {
        // Bytes per table row: a 24-byte name, then rate, start and length.
        const ENTRY: usize = 36;
        let word = |at: usize| {
            let b = bytes.get(at..at + 4).ok_or("short sound bank")?;
            Ok::<_, &'static str>(u32::from_le_bytes(b.try_into().unwrap()) as usize)
        };
        if !bytes.starts_with(b"NSB1") {
            return Err("not a sound bank");
        }
        let count = word(4)?;
        let body = bytes.get(8 + count * ENTRY..).ok_or("short sound bank")?;
        // Copied once into aligned memory. It lives as long as the game does.
        let samples: &'static [i16] = body
            .chunks_exact(2)
            .map(|b| i16::from_le_bytes([b[0], b[1]]))
            .collect::<Vec<_>>()
            .leak();
        let mut clips = BTreeMap::new();
        for i in 0..count {
            let at = 8 + i * ENTRY;
            let name = std::str::from_utf8(&bytes[at..at + 24])
                .map_err(|_| "bad clip name")?
                .trim_end_matches('\0');
            let (rate, first, length) = (word(at + 24)?, word(at + 28)?, word(at + 32)?);
            let data = samples
                .get(first..first + length)
                .ok_or("clip outside bank")?;
            clips.insert(
                name,
                Clip {
                    data,
                    speed: rate as f32 / RATE,
                },
            );
        }
        Ok(Self { clips })
    }

    /// A clip by its exact name. The name comes from our own tables, so a miss
    /// means the bank is out of date.
    pub fn clip(&self, name: &str) -> Clip {
        *self
            .clips
            .get(name)
            .unwrap_or_else(|| panic!("no sound {name}. Run python3 -B tools/pack_sounds.py"))
    }

    /// Every variant of a sound: `door_open` finds `door_open_0`, `door_open_1`.
    /// A sound without numbered variants is its own only variant.
    pub fn variants(&self, stem: &str) -> Vec<Clip> {
        let numbered: Vec<_> = (0..)
            .map_while(|i| self.clips.get(format!("{stem}_{i}").as_str()).copied())
            .collect();
        if numbered.is_empty() {
            vec![self.clip(stem)]
        } else {
            numbered
        }
    }
}

/// The shared bank, unpacked on first use.
pub fn bank() -> &'static Bank {
    static BANK: OnceLock<Bank> = OnceLock::new();
    BANK.get_or_init(|| {
        let mut all = Bank::load(include_bytes!("../../assets/sfx/bank.bin")).expect("invalid sound bank");
        let speech = Bank::load(include_bytes!("../../assets/sfx/speech.bin")).expect("invalid speech bank");
        // Announcements from the script join those that play now and then. The
        // apology after the broadcast has its own moment.
        let first = all.variants("pa").len();
        let more = speech.clips.iter().filter(|(name, _)| name.starts_with("pa_") && **name != "pa_sorry_0");
        for (i, (_, clip)) in more.enumerate() {
            all.clips.insert(format!("pa_{}", first + i).leak(), *clip);
        }
        all.clips.extend(speech.clips);
        all
    })
}

/// Wrong magic bytes, a missing table and missing samples must all be refused.
#[test]
fn damaged_banks_are_rejected() {
    assert!(Bank::load(b"NSB2").is_err());
    assert!(Bank::load(b"NSB1\x01\0\0\0").is_err());
    let mut entry = b"NSB1\x01\0\0\0".to_vec();
    entry.extend([b'a'; 24]);
    for word in [44100u32, 0, 5] {
        entry.extend(word.to_le_bytes());
    }
    // The table promises five samples but none follow.
    assert!(Bank::load(entry.leak()).is_err());
}

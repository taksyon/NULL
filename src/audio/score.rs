//! The soundtrack: four recorded pieces, one for each level of danger, blended as it changes.
//!
//! The pieces are recordings, cut by `tools/pack_music.py` so that each can go round
//! for ever. The game picks the mix from [`Ambience::tension`]:
//!
//! ```text
//!               calm    noticed   searching   combat
//!   calm        ######  #####     ##          #        a drone of D and A over a slow bass
//!   noticed             ######                         a low D, struck, and small ticks
//!   searching                     ######               a pulse of sixteenths on B flat
//!   combat                                    ######   drums and a distorted bass
//! ```
//!
//! The calm piece never quite leaves. It is the thread that the others are hung on,
//! and what is still there when they go. But each of the others brings a bass of its
//! own, on another note, and two basses are mud: so the calm piece loses its bottom
//! as soon as there is danger, and gets it back when the danger is over.
//!
//! All four play from one clock, also while they are silent. The three of danger are
//! in the same tempo and are cut on the same bar lines, so when one takes over from
//! another both are heard for a moment and their drums fall together. The calm piece
//! is a little slower and has no beat.
//!
//! Changes wait for the music. A rise in danger comes in on the next beat, soon
//! enough to feel like a reaction. Calming down waits for the next bar and fades
//! slowly, so a guard losing interest for a second doesn't chop the music up.
use super::dsp::{cutoff, Glide, OnePole, Svf, Tune, BLOCK, RATE};
use super::Ambience;
use std::sync::OnceLock;

/// One bar of the three pieces with a beat: four beats at 96 a minute, exactly
/// 2.5 seconds.
const BAR: usize = 110_250;
/// Frames in one beat. Half a frame too few: only tests count with it, the score
/// itself divides the bar.
#[cfg(test)]
const BEAT: usize = BAR / 4;

/// Pieces in the score, always in the order calm, noticed, searching, combat.
const PIECES: usize = 4;
const NAMES: [&str; PIECES] = ["calm", "noticed", "searching", "combat"];
/// The calm piece's place in the list. It alone is thinned out by danger.
const CALM: usize = 0;

/// How loud each piece is played. They are stored as loud as they can be. Measured:
/// with these numbers calm is as loud as the music it replaced (-26 LUFS at full
/// music volume), and each step of danger is louder than the one before, as it was
/// (noticed -25.4, searching -23, combat -18).
const LEVEL: [f32; PIECES] = [0.198, 0.42, 0.31, 0.45];

/// Volume of each piece at some levels of tension. Order is calm, noticed,
/// searching, combat. The levels are the ones the game really has (`Game::tension`):
/// a guard growing alert climbs to 0.4 and is suspicious at 0.35, somebody looking
/// into a noise is 0.5, the alarm 0.6, a search 0.65, a fight 1, and all of them
/// less from far away. So each piece owns a stretch in which it plays alone over
/// the calm one, and only the way from one stretch to the next is a blend.
const PLAN: [(f32, [f32; PIECES]); 7] = [
    (0., [1., 0., 0., 0.]),
    (0.25, [0.8, 1., 0., 0.]),
    (0.4, [0.8, 1., 0., 0.]),
    (0.5, [0.4, 0., 1., 0.]),
    (0.7, [0.4, 0., 1., 0.]),
    (0.9, [0.2, 0., 0., 1.]),
    (1., [0.2, 0., 0., 1.]),
];
/// Below this the calm piece is taken away while there is danger, in Hz. Its bass
/// is at 49 and 73, its drone begins at 147.
const THIN: f32 = 150.;

/// Piece volumes for any tension, between the two nearest rows of [`PLAN`]. Two
/// pieces are strangers to each other, so it is their power that is shared out in
/// between: shared out by volume, both would be too quiet halfway.
fn plan(tension: f32) -> [f32; PIECES] {
    let tension = tension.clamp(0., 1.);
    let i = PLAN.iter().rposition(|p| p.0 <= tension).unwrap_or(0);
    let (from, a) = PLAN[i];
    let (to, b) = PLAN[(i + 1).min(PLAN.len() - 1)];
    let t = if to > from {
        (tension - from) / (to - from)
    } else {
        0.
    };
    std::array::from_fn(|k| (a[k] * a[k] + (b[k] * b[k] - a[k] * a[k]) * t).sqrt())
}

// --- The recordings ----------------------------------------------------------

/// One recording, as `tools/pack_music.py` wrote it.
struct Piece {
    /// Left and right, 16 bits each, lowest byte first.
    frames: &'static [u8],
    /// Frames of the recording per frame of output: some are stored at half the rate.
    speed: f64,
    /// Where the part that repeats begins and ends, in frames of the recording.
    /// What lies before it is played once.
    begin: usize,
    end: usize,
}

impl Piece {
    /// One frame. Past the end the piece is at its beginning again.
    #[inline]
    fn frame(&self, mut k: usize) -> [f32; 2] {
        if k >= self.end {
            k -= self.end - self.begin;
        }
        let b = &self.frames[k * 4..k * 4 + 4];
        [
            i16::from_le_bytes([b[0], b[1]]) as f32,
            i16::from_le_bytes([b[2], b[3]]) as f32,
        ]
    }

    /// Where in the recording the clock is, when it shows so many frames of output.
    fn place(&self, clock: f64) -> f64 {
        let at = clock * self.speed;
        let (begin, end) = (self.begin as f64, self.end as f64);
        if at < end {
            at
        } else {
            begin + (at - begin) % (end - begin)
        }
    }
}

/// Read the table at the front of the file and check that every piece it lists
/// really lies inside the file, and that those with a beat are whole bars long.
/// Bad data is an error here, not a crash or a stumble later.
fn load(bytes: &'static [u8]) -> Result<[Piece; PIECES], &'static str> {
    // Bytes per table row: a 12-byte name, then rate, first frame, once and round.
    const ENTRY: usize = 28;
    let word = |at: usize| {
        let b = bytes.get(at..at + 4).ok_or("short music file")?;
        Ok::<_, &'static str>(u32::from_le_bytes(b.try_into().unwrap()) as usize)
    };
    if !bytes.starts_with(b"NMU2") {
        return Err("not a music file");
    }
    let count = word(4)?;
    let body = bytes.get(8 + count * ENTRY..).ok_or("short music file")?;
    let mut found: [Option<Piece>; PIECES] = Default::default();
    for i in 0..count {
        let at = 8 + i * ENTRY;
        let name = std::str::from_utf8(&bytes[at..at + 12])
            .map_err(|_| "bad piece name")?
            .trim_end_matches('\0');
        let (rate, first) = (word(at + 12)?, word(at + 16)?);
        let (once, round) = (word(at + 20)?, word(at + 24)?);
        let frames = body
            .get(first * 4..(first + once + round) * 4)
            .ok_or("piece outside music file")?;
        // A round must be longer than what is mixed in one go, or reading would
        // run past its end twice.
        if rate == 0 || round < BLOCK * 4 {
            return Err("empty piece");
        }
        let Some(k) = NAMES.iter().position(|n| *n == name) else {
            continue;
        };
        // The three with a beat must come round on a bar line, or they would drift
        // apart from each other.
        if k != CALM && (once != 0 || (round as f64 * RATE as f64 / rate as f64) % BAR as f64 != 0.) {
            return Err("piece cut off the bar");
        }
        found[k] = Some(Piece {
            frames,
            speed: rate as f64 / RATE as f64,
            begin: once,
            end: once + round,
        });
    }
    if found.iter().any(|p| p.is_none()) {
        return Err("a piece is missing");
    }
    Ok(found.map(|p| p.unwrap()))
}

/// The pieces, checked on first use.
fn pieces() -> &'static [Piece; PIECES] {
    static ALL: OnceLock<[Piece; PIECES]> = OnceLock::new();
    ALL.get_or_init(|| {
        load(include_bytes!("../../assets/sfx/music.bin"))
            .expect("invalid music. Run tools/pack_music.py")
    })
}

// --- Playback --------------------------------------------------------------

/// Plays the pieces and decides when their volumes may change.
#[derive(Default)]
pub struct Score {
    /// The clock: frames of output since the music began, at normal speed. All
    /// pieces read their place from it, which is what keeps them in time.
    position: f64,
    /// Tension as the music understands it: changes only on a beat or a bar.
    heard: f32,
    /// The beat now playing, used to notice when the next one begins.
    beat: usize,
    /// Volume of each piece, sliding towards the plan.
    volume: [Glide; PIECES],
    /// How far the calm piece has lost its bottom, 0..1, and the filter that takes it.
    thin: Glide,
    thin_filter: [Svf; 2],
    /// Overclock dulls the whole score as well as slowing it.
    drag: Glide,
    drag_filter: [OnePole; 2],
    started: bool,
}

impl Score {
    /// Add the score to `out`. `pace` slows it like a tape during Overclock.
    pub fn mix(&mut self, out: &mut [[f32; 2]], scene: &Ambience, pace: f32) {
        let frames = out.len();
        debug_assert!(frames <= BLOCK);
        // Act on a new beat, or at once if nothing has played yet.
        let beat = (self.position * 4. / BAR as f64) as usize;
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
        // The bottom goes as fast as another bass arrives, and comes back as slowly
        // as that one leaves.
        // Squared: the bottom leaves no sooner than the power of another bass arrives.
        let danger = (self.heard * 4.).clamp(0., 1.).powi(2);
        let going = danger > self.thin.value();
        self.thin.aim(danger, if going { 0.18 } else { 1.4 }, frames);
        self.drag.aim(((1. - pace) * 2.).clamp(0., 1.), 0.1, frames);
        let thin_tone = Tune::new(THIN, 0.7);
        // At normal speed the cutoff is so high that the filter does nothing.
        let drag_tone = cutoff(18000. * (700f32 / 18000.).powf(self.drag.value()));

        // Mix one piece at a time across the block. Finding its place needs a
        // division, so it is done once per piece here instead of once per sample.
        let mut sum = [[0f32; 2]; BLOCK];
        for (i, (piece, volume)) in pieces().iter().zip(&mut self.volume).enumerate() {
            if volume.silent() {
                continue;
            }
            let start = piece.place(self.position);
            let step = pace as f64 * piece.speed;
            for (n, slot) in sum[..frames].iter_mut().enumerate() {
                let position = start + step * n as f64;
                let at = position as usize;
                let part = (position - at as f64) as f32;
                let (a, b) = (piece.frame(at), piece.frame(at + 1));
                let level = volume.next() * (LEVEL[i] / 32768.);
                let thin = if i == CALM { self.thin.next() } else { 0. };
                for ear in 0..2 {
                    let mut s = a[ear] + (b[ear] - a[ear]) * part;
                    if i == CALM {
                        // What is neither low nor in the band around the cutoff is high.
                        let (low, band) = self.thin_filter[ear].run(s, &thin_tone);
                        s -= (low + band) * thin;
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The recordings go round without a click: in both ears the step from the
    /// last frame to the first is no bigger than the steps just before and just
    /// after it. And each begins where the table says, with something in it.
    #[test]
    fn every_piece_begins_again_without_a_step() {
        for (piece, name) in pieces().iter().zip(NAMES) {
            for ear in 0..2 {
                let value = |k: usize| piece.frame(k)[ear] / 32768.;
                let step = |k: usize| (value(k + 1) - value(k)).abs();
                let seam = step(piece.end - 1);
                let near = (piece.end - 400..piece.end - 1)
                    .chain(piece.begin..piece.begin + 100)
                    .map(step)
                    .fold(0., f32::max);
                assert!(seam <= near, "{name}: seam {seam} against {near}");
                assert!((piece.begin..piece.end).any(|k| value(k).abs() > 0.1), "{name} is silent");
            }
        }
        // The calm piece begins in silence, the way in.
        assert!((pieces()[CALM].frame(0)[0] / 32768.).abs() < 1e-3);
        assert!(pieces()[CALM].begin > 0);
    }

    /// Calm, the score is the recording and nothing else: no filter has touched it.
    #[test]
    fn calm_is_the_recording_untouched() {
        let piece = &pieces()[CALM];
        let mut score = Score::default();
        // In the part with the bass, and late enough for the volume to have arrived.
        score.position = (piece.begin * 2 + BAR) as f64;
        for _ in 0..(5. * RATE) as usize / BLOCK {
            score.mix(&mut [[0.; 2]; BLOCK], &Ambience::default(), 1.);
        }
        let at = (score.position * piece.speed) as usize;
        assert_eq!(at as f64, score.position * piece.speed);
        let mut out = [[0.; 2]; BLOCK];
        score.mix(&mut out, &Ambience::default(), 1.);
        for n in (0..BLOCK).step_by(2) {
            for ear in 0..2 {
                let wanted = piece.frame(at + n / 2)[ear] * LEVEL[CALM] / 32768.;
                assert!((out[n][ear] - wanted).abs() < 2e-5, "{} against {wanted}", out[n][ear]);
            }
        }
    }

    /// At half speed the clock runs half as fast and every piece is read half as
    /// fast, so they stay in step with each other, and the sound stays smooth.
    #[test]
    fn slowed_down_the_pieces_stay_in_step() {
        let scene = Ambience { tension: 1., ..Default::default() };
        let mut score = Score::default();
        score.position = (BAR * 3) as f64;
        for _ in 0..(3. * RATE) as usize / BLOCK {
            score.mix(&mut [[0.; 2]; BLOCK], &scene, 1.);
        }
        let from = score.position;
        let mut out = [[0.; 2]; BLOCK];
        score.mix(&mut out, &scene, 0.5);
        assert_eq!(score.position - from, BLOCK as f64 / 2.);
        // Combat is stored at the full rate: every second frame of output is one of
        // its own, under the little that is left of the calm piece.
        let (combat, calm) = (&pieces()[3], &pieces()[CALM]);
        let quiet = LEVEL[CALM] * 0.2 * 1.05;
        for n in (0..BLOCK).step_by(2) {
            let wanted = combat.frame(combat.place(from) as usize + n / 2)[0] * LEVEL[3] / 32768.;
            let under = calm.frame((calm.place(from) + n as f64 / 4.) as usize)[0].abs() / 32768.;
            assert!((out[n][0] - wanted).abs() <= under * quiet + 0.02, "{} against {wanted}", out[n][0]);
        }
    }

    /// The three with a beat are whole bars long, so that their drums still fall
    /// together after any number of rounds. Damaged files are refused.
    #[test]
    fn pieces_with_a_beat_come_round_on_the_bar() {
        for piece in &pieces()[1..] {
            let round = (piece.end - piece.begin) as f64 / piece.speed;
            assert_eq!(round % BAR as f64, 0.);
            assert_eq!(piece.begin, 0);
        }
        assert!(load(b"NMU1").is_err());
        assert!(load(b"NMU2\x04\0\0\0").is_err());
        // A table that promises a piece of which no frame follows.
        let mut short = b"NMU2\x01\0\0\0".to_vec();
        short.extend(b"calm\0\0\0\0\0\0\0\0");
        for word in [22050u32, 0, 10, 100] {
            short.extend(word.to_le_bytes());
        }
        assert!(load(short.leak()).is_err());
        // A whole file with only one of the four pieces.
        let mut lonely = b"NMU2\x01\0\0\0".to_vec();
        lonely.extend(b"calm\0\0\0\0\0\0\0\0");
        for word in [22050u32, 0, 10, 100] {
            lonely.extend(word.to_le_bytes());
        }
        lonely.resize(lonely.len() + 110 * 4, 0);
        assert!(load(lonely.leak()).is_err());
        // A piece with a beat that is not a whole number of bars.
        let mut odd = b"NMU2\x01\0\0\0".to_vec();
        odd.extend(b"combat\0\0\0\0\0\0");
        for word in [44100u32, 0, 0, 1000] {
            odd.extend(word.to_le_bytes());
        }
        odd.resize(odd.len() + 1000 * 4, 0);
        assert!(load(odd.leak()).is_err());
    }

    /// A piece finds its place from the clock alone: the way in once, then round
    /// and round, however long the game has been running.
    #[test]
    fn the_clock_finds_the_place_in_every_round() {
        let piece = &pieces()[CALM];
        let (begin, end) = (piece.begin as f64, piece.end as f64);
        assert_eq!(piece.place(0.), 0.);
        assert_eq!(piece.place((end - 1.) / piece.speed), end - 1.);
        assert_eq!(piece.place(end / piece.speed), begin);
        // Ten hours in, still inside what repeats, and exact to a hundredth of a frame.
        let late = 10. * 3600. * RATE as f64;
        let place = piece.place(late);
        assert!(place >= begin && place < end);
        let next = piece.place(late + 1.);
        assert!((next - place - piece.speed).abs() < 0.01 || next < place);
    }

    /// Played across the end of each piece, the score is as smooth as anywhere else.
    #[test]
    fn the_score_plays_across_the_end_of_every_piece() {
        for (k, piece) in pieces().iter().enumerate() {
            let tension = PLAN[k].0;
            let scene = Ambience { tension, ..Default::default() };
            let end = piece.end as f64 / piece.speed;
            let run = |score: &mut Score, blocks: usize| {
                let (mut worst, mut last) = (0f32, None);
                for _ in 0..blocks {
                    let mut out = [[0.; 2]; BLOCK];
                    score.mix(&mut out, &scene, 1.);
                    for frame in out {
                        worst = worst.max((frame[0] - last.unwrap_or(frame[0])).abs());
                        last = Some(frame[0]);
                    }
                }
                worst
            };
            let mut score = Score::default();
            // Long enough for the volumes to settle, then a bar from the middle.
            score.position = end - (BAR * 6) as f64;
            run(&mut score, BAR * 2 / BLOCK);
            let before = run(&mut score, BAR * 3 / BLOCK);
            score.position = end - (BLOCK * 40) as f64;
            let across = run(&mut score, 80);
            assert!(score.position > end);
            assert!(across <= before * 1.2, "{}: {across} against {before}", NAMES[k]);
        }
    }

    /// The timing rule from the top of this file.
    #[test]
    fn danger_enters_on_a_beat_and_leaves_on_a_bar() {
        let mut score = Score::default();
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
        assert_eq!(plan(2.), PLAN[6].1);
        // A quarter of the way from searching to combat: a quarter of the power.
        let between = plan(0.75);
        assert!((between[3] - 0.5).abs() < 1e-6);
        assert!((between[2] - 0.75f32.sqrt()).abs() < 1e-6);
    }

    /// What the game calls suspicious, looking into a noise, alarm, search and
    /// fight (`Game::tension`) each has one piece over the calm one, not a mix of
    /// two with two basses.
    #[test]
    fn every_state_of_the_game_has_a_piece_of_its_own() {
        for (tension, owner) in [(0.35, 1), (0.5, 2), (0.6, 2), (0.65, 2), (1., 3)] {
            let volumes = plan(tension);
            for k in 1..PIECES {
                assert_eq!(volumes[k], if k == owner { 1. } else { 0. }, "{tension}");
            }
        }
    }

    /// With danger the calm piece gives up its bass, and only then. Calm, it is
    /// the recording untouched.
    #[test]
    fn danger_takes_the_bottom_of_the_calm_piece() {
        // How strong the score is at 49 Hz, the G of the calm bass, over ten seconds.
        let bottom = |tension: f32| {
            let mut score = Score::default();
            let scene = Ambience { tension, ..Default::default() };
            // Into the part with the bass: the way in has none.
            score.position = (pieces()[CALM].begin + BLOCK) as f64 / pieces()[CALM].speed;
            let (mut re, mut im, mut n) = (0f64, 0f64, 0usize);
            for block in 0..(10. * RATE) as usize / BLOCK {
                let mut out = [[0.; 2]; BLOCK];
                score.mix(&mut out, &scene, 1.);
                // Let volumes and filter settle first.
                if block > (3. * RATE) as usize / BLOCK {
                    for frame in out {
                        let turn = std::f64::consts::TAU * 49. * n as f64 / RATE as f64;
                        re += frame[0] as f64 * turn.cos();
                        im += frame[0] as f64 * turn.sin();
                        n += 1;
                    }
                }
            }
            (re.hypot(im) / n as f64) as f32
        };
        let mut calm = Score::default();
        let mut out = [[0.; 2]; BLOCK];
        calm.position = 1e6;
        calm.mix(&mut out, &Ambience::default(), 1.);
        assert_eq!(calm.thin.value(), 0.);
        let (full, thinned) = (bottom(0.), bottom(0.25));
        // Noticed plays the calm piece at 0.7. Without its bass far less is left.
        assert!(thinned < full * 0.2, "{thinned} against {full}");
    }
}

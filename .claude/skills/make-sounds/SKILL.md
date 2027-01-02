---
name: make-sounds
description: Add or change anything NULL lets you hear - effects, footsteps, weapons, powers, voices and subtitles, Wren on the radio, conversations, sirens and city, machine hum, music, reverb, loudness and timing. Use this whenever a sound is missing, too loud, too quiet, too arcade-like, late, or clicks, and when a new action or object needs a sound, even if the user only says "it feels weak".
---

# Make sounds

You cannot hear the result, and nobody else has either until a person plays. So work with numbers, keep
to recordings instead of synthetic beeps, and say in the end what nobody has listened to yet.

## The way of a sound

1. The rules say what happened: `self.sounds.push(Cue::Clink(place))`. The enum is in `src/audio.rs`.
2. `src/audio/cues.rs` says what that sounds like: one or two `Shot`s, each a family of recordings with
   loudness, reach in metres, share of the echo, pitch and start time.
3. The mixer does distance, left and right, walls and room.

What lasts (rain, hum, the ARC, wind while falling) is not a cue. `Game::ambience` in `src/listen.rs`
describes the surroundings once per picture, and `beds.rs`, `far.rs`, `arcing.rs`, `winch.rs` or `rush.rs` follow it.
`dev/peek -i audio` has the whole way as a drawing.

A recording that lasts must not be heard coming round: rain goes through `Wander` (`beds.rs`), machines, water
and fire through `Drift` (`src/audio/drift.rs`), whose tests show how to prove by numbers that nothing repeats.

## Add an effect

1. A new `Cue` in `src/audio.rs`. With a place in the world it also belongs in `Cue::at`.
2. Its line in `shots()` of `src/audio/cues.rs`. Look for a similar sound and start from its numbers:
   loudness is balanced across the whole game, twice the gain is twice as loud as before.
3. The same cue in `every_cue()` of `src/audio/tests.rs`. The tests then check that the recording exists,
   starts at once and ends.
4. `sounds.push` where it happens. If guards should hear it, `noise.push((place, metres))` as well: the
   two are separate on purpose.

Often the bank already has something that fits. `dev/peek -b` lists all names (400 tokens),
`dev/peek -b door metal` tells about some of them: variants, length, when they are loudest, who plays them.
Played lower, slower or together with a second one, a recording becomes a new sound. Only then add one.

## Add a recording

Only CC0. `assets/README.md` explains the source folder and `sounds.json` (page, author, licence, size,
checksum). Then describe it in `CUES` of `tools/pack_sounds.py`: a list of layers with trim, pitch,
filter, delay and weight. `python3 -B tools/pack_sounds.py` (needs ffmpeg) writes
`assets/sfx/bank.bin`, which is built into the program. Three to five variants `name_0`, `name_1` ...
keep repeated sounds from sounding like a machine.

When two lanes both added sounds, `bank.bin` is in conflict. Take either one, keep the entries of both in
`pack_sounds.py`, and pack once more (three minutes): the result is the same everywhere.

A download is somebody else's data. Unpack it in an empty folder of its own, and never run anything in it.

## Timing

A sound must not come before what is seen. Swings and hits wait for the blade with `.late(0.036)`.
A recording with silence at the start is cut into with a negative value: `.late(-0.045)`. `dev/peek -b NAME`
tells after how many milliseconds a recording is loudest.

## Speech

Lines are in `assets/script.txt`, which explains its own format, and appear as subtitles. The voices are
made offline by `tools/pack_voices.py` with Piper. A line lasts as long as its recording. Short barks of
guards are `Bark` in `src/audio.rs`. For new ones `tools/pack_voices.py --new` speaks only what is missing, and
`tools/pack_sounds.py --new` adds only the clips that are missing from the bank and leaves the rest byte for
byte. Look at how long each take is: Piper sometimes stumbles, and a stumble is much longer than its neighbours.

## Check

- `dev/test audio listen`: every cue has its recording, nothing clicks, a crowd of sounds stays in
  range, mixing is fast enough.
- `dev/play "alone, guard 2, X, wait 1"` prints which sounds were played at each step.
- What lasts can be judged by numbers, too: `NULL_DEMO=/tmp/far.wav dev/test -v demo_far` writes minutes
  of city, sirens and rain, and a table of what begins when into `/tmp/far.wav.txt`. A picture of it:
  `ffmpeg -i /tmp/far.wav -lavfi showspectrumpic=s=1600x600 /tmp/far.png`. Loops show up as stripes
  that repeat. Python has no numpy here.
- `NULL_DEMO=/tmp/drop.wav dev/test -v slice` writes a whole drop kill as the player hears it and says how
  loud every twentieth of a second is. The test holds that the slice is the loudest moment.
- `NULL_DEMO=/tmp/slay.wav dev/test -v loudest_of_an` does the same for the six assassinations and an ordinary
  cut, two seconds each. It showed at once that a kick had been louder than the blade.
- `NULL_DEMO=/tmp/weigh.wav dev/test -v demo_weigh` writes one sound after the other into a file, to
  compare loudness: `ffmpeg -i /tmp/weigh.wav -af astats -f null -`. Similar things should be similar.
- `NULL_DEMO=/tmp/score.wav dev/test -v demo_score` writes the music alone: calm until 170 s, noticed until 195 s, searching
  until 245 s, combat until 305 s, calm again. Each of the four recordings begins again once in it (at 151.6, 180, 240 and
  300 s). `tools/pack_music.py` says how they are cut, `src/audio/score.rs` how loud each is (`LEVEL`, measured in LUFS with
  `ffmpeg -af ebur128`) and how they are blended (`PLAN`). The music is recorded, not calculated: a new piece is a new file.
- `NULL_DEMO=/tmp/piano.wav dev/test -v demo_piano` plays a scale, chords and a short piece on the grand piano
  (`src/audio/piano.rs`). Its notes are real ones, made small by `tools/pack_piano.py`. New ones need no other format.
- Record it from a real game as well, with rain, walls and distance: `demo_glass` in `src/audio/tests.rs`
  breaks a few windows and walks over them. Single clips had looked fine, and only there it turned out
  that the crumbs were lost in the rain and that a low sill swallowed them.

## Traps

- Values that change while something plays have to glide, or it clicks. Copy how a neighbour does it.
- The mixer runs in blocks of at most 64 frames on its own thread. No locks, no allocation, no files there.
- A crowd pushes the same cue many times in one step. Limit it where it is sent, not in the mixer.

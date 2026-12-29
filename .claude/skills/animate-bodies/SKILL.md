---
name: animate-bodies
description: Animate the player's arms and hands in first person, blade cuts, launcher, gestures of powers, climbing hands, head movement, the player's own body and the people of NULL. Use this for anything about hands, wrists, fingers, grips, weapons in view, swings, recoil, idle motion, walking, ragdolls or "make it look more natural", and before running Blender or changing a file in tools/arm_*.py or a .nac file.
---

# Animate hands, weapons and people

## Who does what

| Part | Clips are made in | Played by | Packed file |
| --- | --- | --- | --- |
| Right arm: blade, bottles | `tools/arm_right.py` | `src/arm_right.rs` | `null_right.nac` |
| Left arm: rest, launcher, powers | `tools/arm_left.py` | `src/arm_left.rs` | `null_left.nac` |
| Fingers on ladders and ledges | `tools/arm_climb.py` | `src/arm_climb.rs` | `null_climb.nac` |
| Whole body from outside, shadow | `tools/player_poses.py` | `src/hero.rs` | `null_clips.nac` |
| Everybody else | `tools/pack_actors.py` | `src/actor.rs` | `clips.nac` |

Two arms never fight over one file, so two people can work on them at the same time.

Three layers, each easy to change alone:

1. **When**: timers in `src/poise.rs`, `src/lefthand.rs`, `src/cuts.rs`. They advance with the
   simulation and never feed back into the rules. A cut hits at the press of the key, the
   edge crosses the picture 0.09 s later (`CROSS`), and the sound waits for the picture.
2. **What**: a clip is a list of key poses in Python. Say where the fist is, where the blade points
   and where the elbow is. The rest is worked out.
3. **How much**: `pose.lay(clip, arm, weight)` in `src/arm_*.rs`, from the least to the most urgent.

Some gestures are made of code because they depend on the place: Impulse (`shove.rs`), throwing
(`heft.rs`), choking (`headlock.rs`), drop kills (`clinch.rs`), rungs and edges (`holds.rs` says where,
`grasp.rs` bends the arm).

## Change a clip

1. Change the poses in `tools/arm_right.py`. Both lists of clips (Python and Rust) have the same order.
2. Look at it without the game, a few seconds:
   `blender -b --factory-startup --disable-autoexec -P tools/cut_view.py -- cut_a` draws one picture per
   1/60 s into `shots/cut-cut_a.png` and prints how far the wrist is bent.
   `tools/hand_view.py -- NAME` shows a grip from all sides.
3. Pack it: `blender -b --factory-startup --disable-autoexec -P tools/pack_player.py -- SOURCE right`.
   SOURCE is the folder that `tools/fetch_actors.py` filled (0.95 GB, not in git).
4. `dev/film hands-cut-a 0.0167 16`. The game is the judge, the sketch has neither sleeve nor light.

Without Blender or the source folder you can still change timing, weights and everything made of
code. Clips that exist can be played faster, later or mixed.

## What makes it look right

- A wrist bends about 40 degrees towards the little finger, 25 towards the thumb, 60 up or down.
  Beyond that the arm looks broken, however good the blade looks.
- The hand leads, the blade follows, and the forearm rolls. Speed comes from a short wind-up, one or two
  pictures at full speed, and a slow end. Quick is good, sudden is not.
- Nothing starts or ends at once: `smooth(t / 0.04)` in, `fading(t, length, 0.2)` out. When one
  gesture interrupts another, `takeover` lets the old one melt away.
- Fingers are never equally bent. A hand at rest moves a little, and never in a rhythm one notices.
- The head goes along by a few degrees (`src/headwork.rs`) and comes back to nothing. The aim
  stays where the mouse put it.
- Never turn an arm by mixing two poses that are half a circle apart: it may flip the wrong way
  round. Go through a pose in between.

## Check

- `dev/test arm_ hands cuts together` includes `no_hand_ever_jumps`: random keys, and no hand may move
  more than a hand's width between two steps. When it fails, `dev/test -v where_hands_jump` tells
  which two gestures meet.
- Films of both hands: names with `both-`. From outside: `hero-`. Own body when looking down: `body-`.
- Every gesture also from odd states: while sprinting, crouched, carrying, on a ladder, right after
  a cut, with an empty launcher.
- A wide and a narrow field of view: `hands-wide`, `hands-narrow`.

## Traps

- Clips and code belong together. Copy the packed file with the change, it is not in git.
- In a lane (`dev/lane`) the packed files are links to the common ones. The packing tools replace the
  link, they do not write through it. If you copy by hand, delete the link first.
- Never call a clip "walk", "run", "sneak" or another gait: `actor.rs` measures the steps of those.
- What moves fast is drawn after the averaging, see the skill draw-things. Skin and sleeves write
  into the alpha channel how they moved, so a new shader for people has to do that, too.

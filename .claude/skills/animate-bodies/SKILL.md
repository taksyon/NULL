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
| What they do while they wait | `tools/actor_habits.py` | `src/habit.rs` | `habits.nac` |
| How everybody walks, runs and turns | `tools/actor_gaits.py` | `src/tread.rs` (feet), `src/gaits.rs` (picture) | `gaits.nac` |
| How they set off, stop and turn round | `tools/actor_steps.py` | `src/footwork.rs` (feet), `src/gaits.rs` (picture) | `steps.nac` |

Two arms never fight over one file, so two people can work on them at the same time.

Three layers, each easy to change alone:

1. **When**: timers in `src/poise.rs`, `src/lefthand.rs`, `src/cuts.rs`. They advance with the
   simulation and never feed back into the rules. A cut hits at the press of the key, the
   edge crosses the picture 0.05 s later (`CROSS`). Sound, blood, push and jerk of the body wait for
   it (`Game::cut_lands`). The next cut may come after 0.31 s (`BEAT`).
2. **What**: a clip is a list of key poses in Python. Say where the fist is, where the blade points
   and where the elbow is. The rest is worked out.
   The launcher is the exception: its round leaves when the fist closes, and that delay is a rule
   (`src/trigger.rs`, `REACH`). The clips `fire` and `dry` in `tools/arm_left.py` close the fist at
   the same moment (`SHUT`). Change both or neither. `Poise::shot` counts from the key,
   `Poise::fired` from the round: smoke, sparks, light and kick follow `fired`.
3. **How much**: `pose.lay(clip, arm, weight)` in `src/arm_*.rs`, from the least to the most urgent.

Some gestures are made of code because they depend on the place: Impulse (`shove.rs`), throwing
(`heft.rs`), choking (`headlock.rs`), drop kills and the roll after a high fall
(`finisher.rs` and `tackle.rs` say when and where, `clinch.rs` bends the arms and in the roll the whole body), rungs and edges (`holds.rs` says where,
`grasp.rs` bends the arm).

## From the rule to the picture

Everything in front of the camera takes this way. Knowing it saves reading six files.

1. `Game::perform` (`poise.rs`), once per step: which act the body is in, and the timers of
   `Poise`. `swing`, `tossed` and `landed` are seconds since it happened, `aim`, `guard`, `armed`,
   `carry` and `grab` are weights from 0 to 1. Fields: `dev/peek Poise`.
2. What a hand has and is busy with: `righthand.rs`, `lefthand.rs`. The rules change at once, the
   hand follows within 0.4 s.
3. `right_arm` and `left_arm` lay clips on top of each other. A new clip or weight goes here.
4. `Hero::raise` (`hero.rs`) hangs both arms on the eyes: steps, breath, the weight of the blade
   (`heavy`), then what is made of code: `grasp::hang`, `headlock::hold`, `clinch::arms`. To move
   a whole hand for a moment, add an offset here, as `fetch` does. +X is left, +Y up, +Z ahead.
5. The result is a `Figure`: matrices for `render.rs`, and what the tests look at.

For a test, `together.rs` has `mash` (somebody hits random keys), `seen` (both hands as the eye sees
them) and `outline` (points on a hand and on what it holds).

## Change a clip

1. Change the poses in `tools/arm_right.py`. Both lists of clips (Python and Rust) have the same order.
2. Look at it without the game, a few seconds:
   `blender -b --factory-startup --disable-autoexec -P tools/cut_view.py -- cut_a` draws one picture per
   1/60 s into `shots/cut-cut_a.png` and prints how far the wrist is bent.
   `tools/hand_view.py -- NAME` shows a grip from all sides.
3. Pack it: `blender -b --factory-startup --disable-autoexec -P tools/pack_player.py -- SOURCE right`.
   SOURCE is the folder that `tools/fetch_actors.py` filled (1.8 GB, not in git).
4. `dev/film hands-cut-a 0.0167 16`. The game is the judge, the sketch has neither sleeve nor light.

Without Blender or the source folder you can still change timing, weights and everything made of
code. Clips that exist can be played faster, later or mixed.

## Two bodies that touch

The assassinations from behind have no clips, because two bodies have to fit each other whoever they are.
Every movement of victim, hands, blade and eyes is a line of notes in `src/score.txt`, which explains its own
format. To change one you need no build:

    cp src/score.txt /tmp/mine.txt               # change it there
    SCORE=/tmp/mine.txt dev/film slay-hush 0.04 32

- Views: `slay-hush`, `-through`, `-kneel`, `-rim`, `-chin`, `-seat`, each with `-side` and `-front`, most of them
  with `-man`, `-woman`. Judge the eyes first, then `-front`: there you see whether a hand hovers.
- `put_hand` (`clinch.rs`) places the wrist, not the palm, and rolls the hand to suit the forearm. With the
  axis `O` it leaves the hand as you turned it, for a palm that lies flat on something.
- The victim is led by the sixteen joints of `ragdoll.rs` and let go with the speeds they have. If a body jerks at
  that moment, its last pose was one that a falling body cannot have: call `settle` before you let go.
- Somebody who is held upright is as still as the dead. Whatever waits for a body to lie still has to
  ask `Limp.led` as well.

## What makes it look right

- A wrist bends about 40 degrees towards the little finger, 25 towards the thumb, 60 up or down.
  Beyond that the arm looks broken, however good the blade looks.
- A wrist bent back by more than 40 degrees spreads the cuff into an open sleeve. It shows in pictures
  0.0083 s apart, not at 0.0167. Turn the elbow of that key first, the blade second.
- The smear of a cut (`src/streak.rs`) asks the clip for the poses in between, 1/240 s apart, so it is
  the same at every frame rate. Sparks and blood of a cut fly from `Game::cut_lands`, when the edge
  arrives. The views `hands-cut-flesh` and `hands-cut-steel` do not show them, this does:
  `dev/play "alone, at 5.3 0 15, look 90 0, wait .3, X, film .0167 12, wait .3"`.
- What makes a cut swift, measured on the one at the end of a fall (`PATH` in `src/raised.rs`), which the player
  likes best: the fist itself crosses the view at 8 to 10 m/s about half a metre ahead, the point turns at 2400
  degrees a second in the middle and less than 1500 before and after, all of it within 0.06 s. Then the arm *stands in
  the picture* on the other side. No wind-up that one could see as a pose of its own, and no exit past the edge.
- Six cuts, each another direction: `hands-cut-a` to `-f` are `cut_a` to `cut_f`, and each ends (`END_A` ...) where the next begins.
  See the whole series with `dev/film hands-combo 0.0167 115`. If you turn an end, turn the next beginning as well.
- The hand leads, the blade follows, and the forearm rolls. Speed comes from a short wind-up, one or two
  pictures at full speed, and a slow end. Quick is good, sudden is not.
- Nothing starts or ends at once: `smooth(t / 0.04)` in, `fading(t, length, 0.2)` out. When one
  gesture interrupts another, `takeover` lets the old one melt away.
- A fist: the handle lies half in the palm, the fingers wrap square to it, the thumb goes over the first two. The numbers are
  in `grips` of `tools/arm_right.py`, a test measures the gaps. `hand_view.py -- sword easy` shows it.
- At a sprint the blade is held the other way round, back along the forearm. The blade hangs on the hand with one
  offset, and `arms::turned(Poise.grip)` turns it inside the hand on top of that: 0 is held as always, 1 along the arm,
  `poise::FLIP` seconds for the flip and the arm's way, 0.05 s when a cut needs it in front. Clips made with
  `back=True` (`dash`, `skid`) expect 1, all others 0. A pose for 1 with the blade at 0 points at the middle of the
  picture, so the arm follows the flip (`arms::carried`), never the other way round. `tools/cut_view.py` draws the
  blade as always, whatever the clip: judge these in the game. See it: `dev/play "alone, look 0 0, wait .5,
  W+SHIFT .1, film .0167 18, W+SHIFT .4"`.
- Fingers are never equally bent. A hand at rest moves a little, and never in a rhythm one notices.
- The head goes along by a few degrees (`src/headwork.rs`) and comes back to nothing. The aim
  stays where the mouse put it.
- Never turn an arm by mixing two poses that are half a circle apart: it may flip the wrong way
  round. Go through a pose in between.

## People, guards and machines

- Jumps and sliding feet in the real mission: `SECONDS=40 dev/test -v everybody_in_the_real_mission` (also `PLACE="0 .3 -44"`,
  `NOISE=30 GOD=1` for an alarm) names the person, the place and the worst step. Then film that one with `stalk`.
- Hand signals and kneeling beside a sleeper: `dev/shot folk-signs folk-signs-side` (`Wits.sign`, `Wits.kneel`, `signal` in
  `src/bearing.rs`).
- Upper bodies: `drill-chat`, `drill-moods` (`-side`, `-far`), `drill-wall`.
- Look at them alive: `COLS=4 dev/film folk-men 3 12`, also `folk-women`, `folk-crowd`, `folk-guards`, `folk-talk`,
  `folk-walk`, `folk-turn-low`, `folk-phone-men`. Up close: `dev/shot people-near- people-face-`. Cameras, guns and
  drones: `dev/shot machine-`. All of these are in `src/folk.rs`, `src/portrait.rs` and `src/tour.rs`.
- Nobody stands still: `src/habit.rs` picks one recording after the other from the number of the person, their
  mood and the time. It is a pure function, so nothing is saved and nobody does what the neighbour does.
  All standing habits begin and end in the same posture. A new one goes into `tools/actor_habits.py`
  and into the lists of `src/habit.rs`, then `tools/pack_actors.py -- SOURCE habits` (2 min).
- The director's evening in his rooms (desk, shelf, drink, window) is `src/evening.rs`: a body from habits.nac, and
  lists of moments for the hands. What he holds hangs on a hand and has the slot of the weapon. Look at
  `dev/film evening-desk 2.5 16`, `evening-shelf 1 16`, `evening-drink 1.1 16`, `evening-window`. An act with an end says
  how long it takes in `Act::span`, and the round (`src/level.rs`, `people`) waits for it.
- Nobody walks like the neighbour: `src/tread.rs` gives every number a manner, with recordings from slow to
  fast, and keeps each foot where it landed. `tools/pack_actors.py -- SOURCE gaits` prints the table `PACES`,
  which goes into `src/tread.rs`. Look at `folk-gaits`, `folk-start`, `folk-spot`, `folk-corner`, `folk-rush`.
  `SLIDES=1 TAIL=400 dev/test -v feet_stand_still` prints how far soles slide.
- Setting off, planned stops and turns of more than 50 degrees by somebody calm (`Mind::Routine`) are recordings
  too: `src/footwork.rs`. The rules say where somebody is and which way they look, the recording follows by metres
  and by angle. Small turns, sudden stops, starts out of a movement and everybody in a hurry have steps made by the
  code in `src/tread.rs`. Which part of which recording: `TAKES` in `tools/actor_steps.py`. Then
  `tools/pack_actors.py -- SOURCE steps` (5 s) writes `steps.nac` and prints the table for `src/footwork.rs`.
  `dev/test -v who_turns_and_who_sets_off` lists who does what, when and where in the mission. `SECONDS=40 dev/test -v
  everybody_in_the_real_mission` tells how far soles slide there, with `NOISE=30 GOD=1` in a fight, with `LIST=1` one
  line for every sole that slid.
- Guards: shapes in `tools/guard_shapes.py`, paint in `tools/guard_paint.py`, all six ranks in one file.
  Try with `tools/pack_guards.py -- SOURCE --quick` (8 min), pack without it at the end (20 min).
- One more civilian: an entry in `assets/actors.json`, one in `MODELS`, one in `role()`, 1 minute of packing.
- The fourth number of a corner's colour tells `src/actor.frag` what it is: 0 photographed, 45 haze of a rotor,
  50 its blades, 60 painted gear, 72 display, 90 glass, 100 glass of a flashlight, 115 lamp, from 128 on the
  plain old armour.
- Nearly all time a person costs goes into light on triangles smaller than a pixel. So each has three meshes
  (`src/thin.rs`): the full one up to 3.5 m, a middle and a far one. Look at a change from 4 and 9 m, too:
  `dev/shot folk-four. folk-eight.`

## The player's suit

- Mask, hood and lenses: `tools/suit_mask.py`, its opening comment is the design. Plates: `suit_plates.py`. Woven
  suit: `suit_cloth.py`. Belt and coat: `player_shapes.py`. How each material looks in the light: `src/suit.glsl`.
- Try it without touching the packed files: `NULL_ASSETS=FOLDER` in front of `tools/pack_player.py` and of every
  `dev/` script. FOLDER needs all other assets as well, links will do. `-- SOURCE outside hands` takes half a
  minute, because it keeps the painted maps; `body arms` paints them again.
- The fourth number of a corner's colour means something else here (list in `tools/suit_shapes.py`), and `dye.a == 3`
  tells the shader so. Blade and launcher come from `src/armor.rs` and `src/launcher.rs`, not from the file.
- The lenses hang on a bone of their own, `TURRET` in `src/hero.rs`. `optic()` there turns them, 0 to 1.
- `dev/shot hero-mask- hero-lobby hero-face. mirror-wash. body-stand. hands-aim. veil-back.`

## Check

- `dev/test arm_ hands cuts together` includes `no_hand_ever_jumps`: random keys, and no hand may move
  more than a hand's width between two steps. When it fails, `dev/test -v where_hands_jump` tells
  which two gestures meet.
- Films of both hands: names with `both-`. The shot: `hands-left-shot`, `hands-left-again`, `hands-left-empty`,
  through the lens `zoom-shot`, from outside `hero-shot`. From outside: `hero-`. Own body when looking down: `body-`.
  The roll after a high fall: `tackle-` through the eyes, `hero-tackle` from outside, `tackle-calm` with little HEAD MOVEMENT.
- Every gesture also from odd states: while sprinting, crouched, carrying, on a ladder, right after
  a cut, with an empty launcher.
- A wide and a narrow field of view: `hands-wide`, `hands-narrow`. For a narrow corridor there is
  no prepared view, play one.
- The head: `dev/play "alone, eyes, ..."` adds to every report how fast the camera moved and
  turned, and its hardest jolt. A jolt lasts one picture, so no film shows it and everybody feels it.

## Traps

- Sleeves are open at the shoulder. An arm made of code may lean ahead and down, never up into the
  picture, or one looks into an empty tube.
- A weight that counts from the last key falls to zero with the next key, and the hand jumps. Carry
  over what the gesture before still held (`Poise.rise`, `takeover`).
- Never push the eyes back or sideways by code. Lamps, signs and people have no solid there, and the
  camera ends up inside them.
- The arms have the nearest part of the depth for themselves: whatever flies disappears behind them, even
  if it is closer to the eyes. Only while they hold somebody or a wall (`Game::clasp`, `on_the_wall`) do
  they share the depth of the world, and drops pass in front of them and behind them.
- Before a blow the eyes race at 20 m/s, so a hand can hang right in front of them for one single
  picture, which nobody finds in steps of .03 s. `film .0083 12` takes every picture there is.
- `where_hands_jump` leaves out the right hand in the first 0.24 s of a cut, and its random player
  never chokes anybody, climbs a ladder or holds a bottle. Film those.
- The lengths of the fingers in front of the camera are not the donor's: `LONGER` in `tools/arm_shape.py`. After a change there pack
  `hands`, then `right left climb`. Whoever moves joints makes a new `Skeleton`: it also keeps the way from joint to joint, and
  only that counts in the game.
- Clips and code belong together. Copy the packed file with the change, it is not in git.
- In a lane (`dev/lane`) the packed files are links to the common ones. The packing tools replace the
  link, they do not write through it. If you copy by hand, delete the link first.
- Hair of the scans is made of paper strips that stick out like flaps. `comb` in `tools/actor_shape.py` cuts them
  short and lays them on the skull. Do not try to hide them with light in the shader.
- A lamp in a mesh has no back (`without` in `tools/guard_forms.py`): `lamps` in `src/squad.rs` adds up its
  faces to learn which way it shines, and a closed box shines nowhere.
- Before you name a new file, ask `git ls-files` whether it exists. `src/footing.rs` was nearly lost that way.
- Never call a clip "walk", "run", "sneak" or another gait: `actor.rs` measures the steps of those.
- What moves fast is drawn after the averaging, see the skill draw-things. Skin and sleeves write
  into the alpha channel how they moved, so a new shader for people has to do that, too.

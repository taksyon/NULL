---
name: see-the-game
description: Look at NULL and try it out without a person at the keyboard. Play it with real key presses by script, photograph any place, film a movement, print a floor plan, compare two builds, run it on the second graphics card. Use this whenever something in the game has to be seen, checked, reproduced or debugged ("does it work", "what does it look like", "this looks odd", "it got stuck"), and before you say that a visible change is done.
---

# See and play the game by script

Run `dev/build` first (30 s). Everything here uses the program as last built, so an old build
shows the old game. Then take the cheapest way that answers the question:

| Question | Way | Time, tokens |
| --- | --- | --- |
| What happens? Rules, movement, guards, sounds | `dev/play "STEPS"` | 0.2 s, 40 a step |
| Does it open for a player? Loading, title, new game, save, load | `dev/start` | 10 s, 60 |
| What does it look like? | `dev/shot NAME...`, look at `shots/sheet.jpg` | 5 s, 1,500 a page |
| How does it move? | `dev/film SHOT STEP COUNT`, look at `shots/film.jpg` | 8 s, 1,500 a page |
| What stands where? | `dev/plan` | 1 s, 900 as letters |
| Did the look stay the same? | `dev/compare OLD_PROGRAM NAME...` | 15 s, a line a view |
| Does an effect stay at the border? | `dev/border VIEW OTHER` | 5 s, 14 lines |

A page costs the same with one picture on it or sixteen, so order everything at once. `COLS` and
`SIZE` arrange it: `COLS=2 SIZE=960x540` for details, `COLS=4 SIZE=480x270` for an overview.
To check a detail, `dev/crop tour-spawn 320x180+600+300 300` enlarges that part into
`shots/crop.jpg`.

## Play

    dev/play "alone, at 0 0 10, look 0 0, guard 2, wait .3, X, wait .8"

```text
  0.30 s  wait .3   at 0.0 0.0 10.0  look 0 0  0.0 m/s  ground, Guard 2.0 m routine  hp 100 flux 100  heard Door
  0.35 s  X         at 0.0 0.0 10.0  look 0 0  0.0 m/s  ground, Guard 2.2 m dead  hp 100 flux 100  "SILENT KILL"  heard Razor, Struck, Body
```

Steps are separated by commas: `W+SHIFT 1.5` holds keys, `X` taps one, `wait`, `look YAW PITCH`,
`turn YAW PITCH SECONDS`, `at X Y Z`, `place LOBBY` (names: `dev/peek cheats::PLACES`), `way X Y Z`
(can a guard walk there?), `guard METRES [me]`, `who METRES` (from now on every report names the
armed characters nearby: place, direction, mood), `eyes` (from now on every report tells how hard
the camera jolted), `round ARC`, `wheel 3 SHIFT` (the lens in the mask: three notches up with SPRINT held; keep SHIFT in the following steps, or it folds), `rich`, `god`, `unseen`, `endless`, `calm`, `fov 100`, `photo`, `film STEP COUNT`.

`stalk 155 2.4 90 1.6` puts the lens 2.4 m from guard 155, 90 degrees round from his front, and keeps it with him, so
that `film` shows people as they really walk, on stairs and through doors (`stalk off` ends it; instead of the number a
word such as `Civilian` or `goes`). `noise X Y Z R` makes people hear something there.
`dev/peek -i rehearsal` has all. The keys are the ones of the README: X blade, G held is the choke
hold, ALT blocks, mouse buttons are LMB (fires the launcher, the round leaves 0.07 s after the press) MMB RMB M4 M5.

The report names the closest person within 12 m, and the guard that `guard` has placed however far
away he goes: his state, what he looks at, how alarmed he is.

- A script begins at the start of the mission, looking 17 degrees up. `look 0 0` comes first when a
  key needs a target.
- Begin with `alone` unless the crowd matters. A hundred people and the cameras do things of their
  own, and the answer changes for reasons that have nothing to do with you. `alone` also kills all
  cameras: to try something with them begin with `unseen`.
- The same key in two steps in a row is one long press. `S, wait .05, S` presses twice.
- Keys never reach the pages of the pause menu. Look at those with `dev/shot player-cheat-page
  player-menu-options`, their keys are tested in `src/testing.rs` and `src/hud.rs`.
- Somebody on the floor below: `guard 2` first, then `at` to go up. `at` into something solid puts
  you on top of it. Of a place with a comma in its name use the part behind it: `place YOUR FLAT`.
- A script cannot save, load, use the title screen or change an option, and it has no step for the
  two special opponents. For those write a test (`src/stress.rs` shows how).
- Some things need time before they can be judged: `wait .3` after `guard`, 1.3 s for a body to
  fall. Glitch goes when the button comes up: `RMB .3, wait .5`.
- With `photo` or `film .05 12` in the script you also get `shots/play.jpg`. Every picture in
  between is drawn too, so averaging, trails and rain look exactly as in play. This is the way to
  film several actions in a row, or anything in a place without a prepared shot.
  Begin before the key: `film .0167 24, wait .04, F`. Otherwise the picture before is missing.

## Photograph

- `dev/shot -l door` lists the prepared views. `dev/shot door` takes all with "door" in the name,
  `dev/shot lobby.` with a dot only that one.
- `dev/shot at=0,1.6,19,0,2,-30` works anywhere: eyes, then the point to look at. Eyes are 1.62 m
  above the floor. Use `dev/plan` to find a spot that is not inside a wall. Pictures are named
  after the eyes: move them by a centimetre for a second view from the same spot.
- A single picture is not averaged, so haze, reflections and thin edges show a pattern that play does not have.
  `MODE=--alive` draws the third of a second before as well: judge light, haze and edges with that.
- `--meter` and `dev/compare` write into `shots/` too. Do not photograph while one of them runs in the
  background, or the page mixes both programs.
- `at=0,1.6,19,0,2,-30,calm` is the same place with LIGHTNING / SOFT, for whatever glows or flickers.
- `MODE=--low` is the low quality, `MODE=--procedural` the game without its packed assets,
  `MODE=--large` 2560x1440. `SIZE` only changes the page: to judge a detail take `--large` and `dev/crop`.
- Breaking glass: `dev/film glass-tough 0.0333 24`, `dev/shot -l glass` lists the other kinds, the
  middle of a break (`-mid`) and what is left of it (`-after`).
- Blood: `gore-street gore-office gore-wall gore-pool` lay it down in different light, `gore-chart`
  shows many marks at once, `hero-gore-` the whole fan from above, `gore-dry-` is BLOOD off,
  `gore-calm-` LIGHTNING / SOFT.
- A photograph is one single picture, in play a dozen are averaged. Thin lines that break into dashes here can be
  whole there: `dev/play "alone, at 3.8 25 -59, look -52 -9, wait .5, photo"` tells.
- `shots/` keeps every picture until you delete it. Look at the sheet, not at an old `tour-*.jpg`.
- `dev/slow shot NAME` uses the graphics card inside the processor. Its compiler is stricter.
- Add a view for everything new that somebody will want to see again: a `Stop` in `stops()` of
  `src/tour.rs` for a place, a `Shot` in `inside()` or `outside()` of `src/portrait.rs` for the
  player. Search one with a similar name and copy it.

## Film

`dev/film hands-cut-a 0.0167 16` takes a view of `src/portrait.rs` or a place of `src/tour.rs`
sixteen times, each 1/60 s later. Use 0.0167 for cuts and shots, 0.05 for walking, 0.1 for slow
things. `MODE=--alive` also draws the pictures in between, as play does.

Something that flickers looks different in every single picture. `LIGHT=only dev/film
marker-street-a 0.0167 600` measures how much light the Glitch marker adds to each picture of ten
seconds and draws the curve as a line of text (`src/footage.rs`). `clear` says how far its lines stand
out from what is behind them: below 15 they are overlooked, 30 to 40 is found at a glance.

## Plans

- `dev/plan -t 0 -12 12 -12 20`: height of the floor, then x from, x to, z from, z to. Letters,
  half a metre each. North is up.
- `dev/plan 5` draws a whole storey as a picture, `shots/plan.png`.
- `dev/plan -l door 5` lists things by name near a height.

## What a script cannot tell

Whether it feels good, whether a sound is pleasant, whether it is fun. Say plainly which of these
nobody has judged yet.

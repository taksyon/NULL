# NULL roadmap

## Where things stand (31 December 2026, eleventh playtest build)

The mission can be played from the street to the roof and back. After the eighth build the wish was for a launcher that is visibly aimed and fired by the fist, a lens that is also its scope, cuts as swift as the one at the end of a fall, a tackle for whoever drops on somebody without wanting to kill, and an undercity whose ceiling stays shut. All of that is in. Beyond it, pictures between two steps of the simulation make movement even on fast displays, the player's own hands play the piano, guards work as a team, and the director has an evening of his own. The [README](README.md) says how to try it.

The tenth build went through the list of what was left: mercy that pays and costs, hints for whoever is new, a hit shape that follows the body, the hands of the first person on the body seen from outside, a coat that stays out of walls, machines and water that never repeat, and fewer walls drawn for nothing.

The eleventh build played the mission by script without any cheat, as a customer, as an assassin, as a loud guest and over the roofs, and repaired what that showed: a first minute that is fair to somebody new, a director with a panic button, guards who leave a customer with a card alone, and a way over the roofs with an honest opening. The spyglass in the penthouse can be looked through, a car waits at the landing pad, the bare corners of the tower tell who was there, and a Glitch in LOW looks as in FULL.

**Next**

1. Whatever the playtest shows. So far only scripts, tests and pictures have judged this build. Nobody has played it with a mouse or listened to it.
2. Speed in the street. The processor is the limit there, with about 1700 draw calls in a picture, 760 of them walls. Rooms behind a blank wall are left out now. Lamps in a texture instead of uniforms would let many chunks of wall become one call. Measured: walls are about 18 % of the processor's time for a street picture, and about 7 % could be won (PERFORMANCE.md). It was not built, because every pixel of a wall would read 20 to 45 more texels.
3. The size of the models, 1.6 GB. Eight models are packed twice, and the photographs of people are larger than most views need.
4. The sound. Machines and water no longer loop, and the loudness of steps, calls, cuts and shots is weighed by a test, but nobody has listened to any of it.
5. The ghost ending played honestly. A script gets two of three proofs unseen; the third storey and the look down the atrium stop it (`how_far_a_ghost_gets` in `src/honest.rs`).
6. A second mission, once the first one feels right.

**Known and left alone**

- Somebody put to sleep wakes after 150 s and rings the alarm unless he was carried 8 m away and laid down. Nobody has played with these numbers, nor with the pay for every third sleeper.
- In LOW thin rods far away get a pale thicker twin, which costs about 70 draw calls in the street. The wires over Fish Lane and the cables of the city have twins too, but the thin original is still drawn under its twin, so a few dashes show through.
- The first camera of a mission that notices the player chirps, says so and takes six times as long, so that whoever stops to read the warning can still step back. Nobody has heard whether the chirp is loud enough.
- Every storey has places to put a sleeper away, by a measurement that walks through locked doors (`src/hideouts.rs`). The top storey has only four.
- The mission ends at the landing pad in the east, not on the top roof. From the middle of that roof nothing but the marker points to the pad; its mast lamp shows from the south edge.
- When the director flees from the player the alarm goes three seconds later. It also goes when he flees from a shot nearby.
- The shot of the launcher is as loud as a guard's rifle at 3 m. An earlier note that it is as quiet as a step had measured the wrong sound.
- The person behind the window that the spyglass shows is a flat dark figure who only paces.
- Judged by numbers and pictures only: how the claw falls and sounds, the shimmer of the mist (`LEVEL` in `src/audio/shimmer.rs`), the stations of the radios, how hard MOTH is, whether guards are too hard to see from afar now (`src/beacon.rs`), and the steps of AUTO on a real display.
- How hard a cut throws the view: 2.5 to 4 times as much as in the seventh build. HEAD MOVEMENT in the options scales it (`src/headwork.rs`).
- A cut decides at the press of the key, and the victim is hit 0.05 s later, when the edge arrives. The word on the display comes at the press.
- The round leaves the launcher 0.067 s after the press, because the arm has to come up first (`REACH` in `src/trigger.rs`). Through the lens it leaves at once.
- The roll after a high fall takes about 1.5 s, at least half a second longer than a drop assassination, and only happens where there is level floor for it. Otherwise it is the blow of before.
- The director's book, pen, bottle and glass have places of their own, but throw no shadow there. His round takes about 100 s longer than in the eighth build.
- Low ceilings, girders, conduits and shelves are solid. A search of the whole mission (`src/blindspots.rs`) still finds 30 places where somebody who stands still can get an eye into something wide: single rods, a cable run in the archive and thin things in the laboratories.
- Patrols are about 4 % slower than in the seventh build, because people slow down before they stop.
- Calm people set off, stop and turn with recorded movements. Turns below 50 degrees, sudden stops and everybody in a hurry still have steps made by code (`src/footwork.rs`).
- Flashes of shots cast shadows now, but only explosions and fires are bright enough for one to notice. LOW and LIGHTNING / SOFT have none.
- Rounds are tested against a trunk and a head that follow the posture. Somebody who cowers is two boxes and lets about 3 rounds in 100 through.
- Guards who work together recognise a runner exactly as soon as guards alone, find him again half as often and cost less health: 244 instead of 396 in a minute of running (`src/runner.rs`).
- Two of five falling claws catch something in a test all over the town, the others hang over a drop and come home. The sign says which it will be.
- The strings of the piano do not visibly vibrate. Tried: from the seat the music stand and the dampers hide it even at twice the true width.
- The way through the canteen and the west alley is not free: of eight scripted walks at each pace all but one were recognised, most of them beside the tower (`src/alleyway.rs`).
- The first guard stands in the gap between the fan housings for six seconds of his round, where he can be seen from the start. He is a small dark figure against a dark wall until about 12 m.
- The west end of the bar on the fourth floor (11, 21.6, -49) is a place to hide. It has only a trace of light from the hall, so that the walls can just be told from the floor. Whether that is enough on a real screen is a question for the playtest.
- A body put onto the stair of the capsule hotel at (19, 4.25, -16) is pushed over its railing.
- In LOW quality fewer pixels are only stretched. Small signs far away become hard to read below 100 %, so AUTO leaves LOW alone.

## The picture

The goal is as close to a photograph as the engine gets. What has been built, and what is still open:

| Part | State |
| --- | --- |
| Geometry on the graphics card, hidden walls left out | Done: `hall.rs`, `hidden.rs`. `--legacy-geometry` still draws the old way, for comparison |
| Materials that share one light model | Done: `lighting.glsl` |
| Light of lamps, computed once at start-up | Done: `bake.rs` |
| Shadows of people and moving things | Done for the moon, flashlights and the nearest lamps. Bodies do not shade themselves |
| Gloom in corners, HDR, tone mapping, glow | Done: `light.rs`, `air.frag`, `lens.frag` |
| Haze in light | Done: every lamp shines through haze (`murk.rs`), flashlights too (`air.frag`) |
| Floors, walls, furniture | Photographed surfaces with dirt and traces of use: `skins.rs`, `surfaces.glsl`, `traces.rs`. Models in every room: `src/rooms/` |
| Glass | Three kinds, each with its own look and its own way to break: `glazing.rs`, `panes.rs`, `shards.rs` |
| Reflections | Wet street, the nearest mirror and the window that matters most for real. All other floors and panes roughly: `echo.rs`, `outlook.rs` |
| Calm edges | Done at FULL: `steady.rs`, which also fills in pixels that were not drawn. At LOW thin lines still flicker |
| Characters from scanned models, with recorded walks | Done: `actor.rs`, `motion.rs` |
| Ray tracing in hardware | Not planned. OpenGL has no way to reach it |

## How changes are judged

`dev/test` before every commit, `dev/compare` for changes that must not be seen, `dev/shot` and `dev/film` for those that should be, `dev/bench` on both graphics cards. Numbers go to [PERFORMANCE.md](PERFORMANCE.md). New assets keep their checksums and licences in `assets/`.

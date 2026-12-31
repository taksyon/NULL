# NULL roadmap

## Where things stand (31 December 2026, tenth playtest build)

The mission can be played from the street to the roof and back. After the eighth build the wish was for a launcher that is visibly aimed and fired by the fist, a lens that is also its scope, cuts as swift as the one at the end of a fall, a tackle for whoever drops on somebody without wanting to kill, and an undercity whose ceiling stays shut. All of that is in. Beyond it, pictures between two steps of the simulation make movement even on fast displays, the player's own hands play the piano, guards work as a team, and the director has an evening of his own. The [README](README.md) says how to try it.

The tenth build went through the list of what was left: mercy that pays and costs, hints for whoever is new, a hit shape that follows the body, the hands of the first person on the body seen from outside, a coat that stays out of walls, machines and water that never repeat, and fewer walls drawn for nothing.

**Next**

1. Whatever the playtest shows. So far only scripts, tests and pictures have judged this build. Nobody has played it with a mouse or listened to it.
2. Speed in the street. The processor is the limit there, with about 1700 draw calls in a picture, 760 of them walls. Rooms behind a blank wall are left out now. The next step would be lamps in a texture instead of uniforms, so that many chunks of wall become one call.
3. The size of the models, 1.6 GB. Eight models are packed twice, and the photographs of people are larger than most views need.
4. The sound. Machines and water no longer loop, and the loudness of steps, calls, cuts and shots is weighed by a test, but nobody has listened to any of it.
5. A telescope. It needs a window with something worth seeing behind it.
6. A second mission, once the first one feels right.

**Known and left alone**

- Somebody put to sleep wakes after 150 s and rings the alarm unless he was carried 8 m away and laid down. Nobody has played with these numbers, nor with the pay for every third sleeper.
- In LOW thin rods far away get a pale thicker twin, which costs about 70 draw calls in the street. Cables that are not rods, such as the string of lights at the start, are still dashed.
- The first camera of a mission that notices the player chirps, says so and takes three times as long. Nobody has heard whether the chirp is loud enough.
- On the fourth floor there is hardly a place to bind a sleeper except the stairs, and nothing shows the distance while carrying him.
- The lamp on the cooling unit of the top roof mirrors as a bright spot in the wet felt.
- Judged by numbers and pictures only: how the claw falls and sounds, the shimmer of the mist (`LEVEL` in `src/audio/shimmer.rs`), the stations of the radios, how hard MOTH is, whether guards are too hard to see from afar now (`src/beacon.rs`), and the steps of AUTO on a real display.
- How hard a cut throws the view: 2.5 to 4 times as much as in the seventh build. HEAD MOVEMENT in the options scales it (`src/headwork.rs`).
- A cut decides at the press of the key, and the victim is hit 0.05 s later, when the edge arrives. The word on the display comes at the press.
- The round leaves the launcher 0.067 s after the press, because the arm has to come up first (`REACH` in `src/trigger.rs`). Through the lens it leaves at once.
- The roll after a high fall takes about 1.5 s, at least half a second longer than a drop assassination, and only happens where there is level floor for it. Otherwise it is the blow of before.
- The director's book, pen, bottle and glass have places of their own, but throw no shadow there. His round takes about 100 s longer than in the eighth build.
- Low ceilings, girders, conduits and shelves are solid. A search of the whole mission (`src/blindspots.rs`) still finds 67 places where somebody who stands still can get an eye into something wide, mostly hanger rods beside the ducts of the laboratories.
- Patrols are about 4 % slower than in the seventh build, because people slow down before they stop.
- Calm people set off, stop and turn with recorded movements. Turns below 50 degrees, sudden stops and everybody in a hurry still have steps made by code (`src/footwork.rs`).
- Flashes of shots cast shadows now, but only explosions and fires are bright enough for one to notice. LOW and LIGHTNING / SOFT have none.
- Rounds are tested against a trunk and a head that follow the posture. Somebody who cowers still lets one round in ten through beside the box, where arms and knees are.
- Guards who work together recognise a runner exactly as soon as guards alone, find him again half as often and cost less health: 244 instead of 396 in a minute of running (`src/runner.rs`).
- Two of five falling claws catch something in a test all over the town, the others hang over a drop and come home. The sign says which it will be.
- The strings of the piano do not visibly vibrate. Tried: from the seat the music stand and the dampers hide it even at twice the true width.
- The way through the canteen and the west alley is not free: of eight scripted walks at each pace all but one were recognised, most of them beside the tower (`src/alleyway.rs`).
- The first guard cannot be seen from where you start. He stands behind the cargo of the crane on purpose, so that the first view stays calm.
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

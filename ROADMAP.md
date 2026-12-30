# NULL roadmap

## Where things stand (30 December 2026, sixth playtest build)

The mission can be played from the street to the roof and back. The fifth playtest asked for a Glitch marker one can see again, in the colours of the jump, a way out of the cells, a piano to play, a city without Asian lettering, a better grapple, a lens in the mask, and a player who looks like the year 2189. All of that is in this build. The [README](README.md) says how to try it.

**Next**

1. Whatever the playtest shows. So far only scripts, tests and pictures have judged this build. Nobody has played it with a mouse or listened to it.
2. Speed. The fifth build made 85 pictures a second at FULL on an RTX 5070 Laptop, the fourth had 107. This one is as fast as the fifth (173 and 168 on an RTX 4090). The largest step would be to draw fewer pixels and let the averaging of `steady.rs` fill in the rest, since almost everything costs time per pixel.
3. The start. Light and shadow of 300,000 surfaces are worked out anew every time, 2.7 seconds. Kept in a file, that is needed once.
4. The size of the models, 1.6 GB. Eight models are packed twice, and the photographs of people are larger than most views need.
5. Steam, servers, fans, showers and running water are still recordings in a loop. Sirens, rain and wind no longer are, and the same trick would fit (`Wander` in `beds.rs`), but somebody should listen first.
6. A second mission, once the first one feels right.

**Known and left alone**

- Sound and feel of the grapple, the lens and the piano have been judged by numbers only. Constants to turn: `src/grapple.rs`, `STEPS` and `GLIDE` in `src/optic.rs`, `CARRIES` (how far playing is heard) in `src/piano.rs`.
- At the lens, everything that waits for USE to come up has a list in `waits` of `src/optic.rs`.
- The strings of the piano do not visibly vibrate, and no hands are shown on its keys.
- Up close at eight times, raindrops near the eye are thick streaks.
- The left hand is out of the picture for most of a cut.
- When an alarm sends many guards off at once, one step of the simulation can take 6 to 9 ms instead of half a one. Spreading the search for paths over several steps would end that.
- A drop kill on somebody behind you turns the view by half a circle, up to 740 degrees a second.
- The way through the canteen and the west alley is safe: seven of seven scripted walks went unseen. Whether that is too easy is a question for the playtest.
- The first guard cannot be seen from where you start. He stands behind the cargo of the crane on purpose, so that the first view stays calm.
- The puddles at the start have hard edges, and the face of Voss looks a little bleached in the light of his study.
- One unlit room on the fourth floor (14, 21.6, -50) is nearly black. It is a place to hide.
- A long message can cover the distance marker for as long as it stands there.
- In one corner of the capsule hotel (19, 4.25, -16) a searching guard can get stuck: 2 of 700 random errands around the start ended there. Patrols are not affected.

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
| Calm edges | Done at FULL: `steady.rs`. At LOW thin lines still flicker |
| Characters from scanned models, with recorded walks | Done: `actor.rs`, `motion.rs` |
| Ray tracing in hardware | Not planned. OpenGL has no way to reach it |

## How changes are judged

`dev/test` before every commit, `dev/compare` for changes that must not be seen, `dev/shot` and `dev/film` for those that should be, `dev/bench` on both graphics cards. Numbers go to [PERFORMANCE.md](PERFORMANCE.md). New assets keep their checksums and licences in `assets/`.

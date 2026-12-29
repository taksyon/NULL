# NULL roadmap

## Where things stand (29 December 2026, fourth playtest build)

The mission can be played from the street to the roof and back. The third playtest asked for hands that hold and relax naturally, stronger gestures, cuts with weight, a launcher that looks like a machine, the ARC, drop kills out of any fall, thrown bodies, hands on ladders and edges, the player as a hologram, a real siren, more Glitch, a glow on cameras, test functions and a start one can believe in. All of it is in this build. The [README](README.md) says how to try it.

**Next**

1. Whatever the playtest shows. So far only scripts, tests and pictures have judged this build. Nobody has played it with a mouse or listened to it.
2. Real letters on the smaller shop signs around the start.
3. More light in tunnels and pipes.
4. Plain spots that nobody has furnished yet: the flat roofs, the terrace, the space below the north stairs.
5. Steam, servers, fans, showers and running water are still recordings in a loop. Sirens, rain and wind no longer are, and the same trick would fit (`Wander` in `beds.rs`), but somebody should listen first.
6. A second mission, once the first one feels right.

**Known and left alone**

- The left hand is out of the picture for most of a cut.
- When an alarm sends many guards off at once, one step of the simulation can take 6 to 9 ms instead of half a one. Spreading the search for paths over several steps would end that.
- A drop kill on somebody behind you turns the view by half a circle, up to 740 degrees a second.
- The way through the canteen and the west alley is safe: seven of seven scripted walks went unseen. Whether that is too easy is a question for the playtest.
- The first guard cannot be seen from where you start. He stands behind the cargo of the crane on purpose, so that the first view stays calm.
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
| Haze in light | Flashlights shine through real haze: `air.frag`. Hanging lamps have a painted cone: `hall.rs` |
| Reflections | Wet street and the nearest mirror for real, all other floors roughly: `echo.rs` |
| Calm edges | Done at FULL: `steady.rs`. At LOW thin lines still flicker |
| Characters from scanned models, with recorded walks | Done: `actor.rs`, `motion.rs` |
| Ray tracing in hardware | Not planned. OpenGL has no way to reach it |

## How changes are judged

`dev/test` before every commit, `dev/compare` for changes that must not be seen, `dev/shot` and `dev/film` for those that should be, `dev/bench` on both graphics cards. Numbers go to [PERFORMANCE.md](PERFORMANCE.md). New assets keep their checksums and licences in `assets/`.

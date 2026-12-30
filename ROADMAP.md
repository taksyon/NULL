# NULL roadmap

## Where things stand (30 December 2026, eighth playtest build)

The mission can be played from the street to the roof and back. After the seventh build the wish was for a blade on the key X that swings fast and hard, hands that hold it firmly, and people who move less primitively. The cuts are new and throw the whole arm and the view, the thumb closes across the fingers, everybody has a way of walking of their own with feet that stay where they land, and guards carry, startle, strike and stagger with the whole body. The [README](README.md) says how to try it.

**Next**

1. Whatever the playtest shows. So far only scripts, tests and pictures have judged this build. Nobody has played it with a mouse or listened to it.
2. Speed in the street. The processor is the limit there now, with about 1900 draw calls in a picture: litter alone is 416 of them, walls 900. Drawing many small things with one call would help more than fewer pixels.
3. The size of the models, 1.6 GB. Eight models are packed twice, and the photographs of people are larger than most views need.
4. Steam, servers, fans, showers and running water are still recordings in a loop. Sirens, rain and wind no longer are, and the same trick would fit (`Wander` in `beds.rs`), but somebody should listen first.
5. A telescope. It needs a window with something worth seeing behind it.
6. A second mission, once the first one feels right.

**Known and left alone**

- Judged by numbers and pictures only: how the claw falls and sounds, the shimmer of the mist (`LEVEL` in `src/audio/shimmer.rs`), the stations of the radios, how hard MOTH is, whether guards are too hard to see from afar now (`src/beacon.rs`), and the steps of AUTO on a real display.
- How hard a cut throws the view: 2.5 to 4 times as much as in the seventh build. HEAD MOVEMENT in the options scales it (`src/headwork.rs`).
- A cut decides at the press of the key, the blade arrives four pictures later. Letting the victim fall only then would look better, but the rules must not wait for the picture.
- Patrols are about 4 % slower than in the seventh build, because people slow down before they stop.
- Starts, stops and turns are made from the walks by code. The recorded ones of the library (`*_walk_start`, `*_turn_left_90` and so on) are not used yet.
- Voss hardly moves at his desk.
- Somebody startled and hit within a few hundredths of a second has arms that jump, because `Motion` can mix only two poses.
- Guards may catch somebody who runs more often than before: 57 instead of 50 % in random walks. The comparison is not clean, because the guards walk other ways now, too.
- Two of five falling claws catch something in a test all over the town, the others hang over a drop and come home. The sign says which it will be.
- At the lens, everything that waits for USE to come up has a list in `waits` of `src/optic.rs`.
- The strings of the piano do not visibly vibrate. Tried: from the seat the music stand and the dampers hide it even at twice the true width. No hands are shown on the keys.
- Up close at eight times, raindrops near the eye are thick streaks.
- The left hand is out of the picture for most of a cut.
- A drop kill on somebody behind you turns the view by half a circle, up to 740 degrees a second.
- The way through the canteen and the west alley is safe: seven of seven scripted walks went unseen. Whether that is too easy is a question for the playtest.
- The first guard cannot be seen from where you start. He stands behind the cargo of the crane on purpose, so that the first view stays calm.
- One unlit room on the fourth floor (14, 21.6, -50) is nearly black. It is a place to hide.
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

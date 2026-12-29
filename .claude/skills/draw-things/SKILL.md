---
name: draw-things
description: Change how NULL looks on the graphics card - shaders (GLSL 1.20), light and shadow, materials, rain, smoke, glow, effects of powers and weapons, screen effects, neon, the display (HUD), menus and text. Use this for every visual effect, for anything that smears, flickers, crawls, is too dark or too bright, is missing in low quality or black on another graphics card, and before touching any .frag, .vert or .glsl file.
---

# Draw things

## The way of a picture

`dev/peek -i render` lists the seven steps of `draw`. Two of them decide most questions:

- **Before or after the averaging.** In FULL quality `settle` (`src/steady.rs`) averages the last dozen
  pictures, which keeps thin cables calm. Whatever is quick, flickers, glows or flies would leave a
  trail there, so it is drawn afterwards: in `fast`, `rain` or `muzzle` of `src/render.rs`. In LOW
  there is no averaging, and the same calls sit in between. Ask for `post == 0` to know.
- **Before or after lens.frag.** The scene is linear light, much brighter than 1 near lamps.
  lens.frag turns it into what the eye sees. Effects of the whole picture (Glitch, Impulse, cameras)
  belong there, the display comes after it.

Scenery is drawn twice, first only its distance, then in colour where it is the nearest. Both
passes must land on exactly the same spot: keep `invariant gl_Position` in `hall.vert` and move
corners in both or in neither.

## Shaders

GLSL 1.20 for every card since 2006, checked by the strictest compiler we have:

- `1.0`, never `1`, for a float. No array initialisers, no `switch`, no bit operations, no
  `texture()`. Loops need a constant bound.
- Shared code is put in at marks like `// SHARED_LIGHT`, `// SHARED_HAZE`, `// SHARED_SHADES`:
  `dev/peek lit` lists them. Lamps, dirt, haze and shadows of people come with these, so a
  new surface should use them instead of its own light.
- Uniforms: `glGetUniformLocation` here remembers its answers, so asking every picture is fine.
- Textures: `grep -n 'UNIT.*= [0-9]' src/*.rs` shows which units are taken. Two things on one unit give
  a black or striped picture on one card and look fine on the other.
- Random numbers come from position and time, not from a sequence. What must repeat uses a hash.
- Noise per pixel is expensive at 2560x1600. Look things up in the wear texture where possible.

## Looks

The world is a dark, wet, dirty night with neon. Black is never fully black, and white only where
a lamp is. New things get wear, rain and the light of the place. Glitch effects use cyan, acid green
and hot pink, move in steps and are over fast. The player must still see where to aim.

Two switches need an answer for every effect:

- **LOW** (`dev/shot` with `MODE=--low`): no lens.frag, no glow, no averaging. A simple version is
  enough, nothing at all is not.
- **LIGHTNING / SOFT**, `settings.flashes == false`: no flashes, no fast flicker. People choose it
  because flashes hurt them. `dev/play "calm, ..."` shows it.

## Things that glow

`add` blending, colours above 1. A light that people see should also light the walls: one flash at
a time goes through `lamps::flash`. It has to be called before the first wall is drawn.

## The display

`src/hud.rs`, letters from `src/letters.rs`. The virtual screen is 720 high and as wide as the window.
Text about keys writes `[USE]` and goes through `Keys::spell`. Leave the middle of the picture free.

## Check

1. `dev/shot` in FULL, `MODE=--low` and `dev/slow shot`, close and from far away, in light and dark.
2. Motion: `dev/play "..., film .0167 16, ..."`, because averaging, trails and flicker only show there.
3. `dev/compare OLD_PROGRAM NAME...` for all the places that should not have changed. Below .01 nobody
   sees it.
4. `dev/bench` before and after when the effect covers much of the picture (skill measure-speed).

A black picture nearly always means a shader that did not compile. The log is in what
`dev/slow shot` prints.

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
  there is no averaging, and the same calls sit in between. Ask for `post == 0` to know. What is
  drawn after `settle` can read the picture so far: `targets.steady.picture()`.
- **Before or after lens.frag.** The scene is linear light, much brighter than 1 near lamps.
  lens.frag turns it into what the eye sees. Effects of the whole picture (Glitch, Impulse, cameras)
  belong there, the display comes after it.

Scenery is drawn twice, first only its distance, then in colour where it is the nearest. Both
passes must land on exactly the same spot: keep `invariant gl_Position` in `hall.vert` and move
corners in both or in neither.

Thousands of small things that fly (`src/splinters.rs`): one small shape, drawn again and again with a
few numbers for each copy. What lies still stays on the card, and heavy sums are done beside the
picture (`Parcel`), or an explosion costs one long picture.

## Shaders

GLSL 1.20 for every card since 2006, checked by the strictest compiler we have:

- `1.0`, never `1`, for a float. No array initialisers, no `switch`, no bit operations, no
  `texture()`. Loops need a constant bound.
- Shared code is put in at marks like `// SHARED_LIGHT`, `// SHARED_HAZE`, `// SHARED_SHADES`:
  `dev/peek lit` lists them. Lamps, dirt, haze and shadows of people come with these, so a
  new surface should use them instead of its own light.
- Uniforms: `glGetUniformLocation` here remembers its answers, so asking every picture is fine.
- Textures: `grep -n 'UNIT.*= [0-9]' src/*.rs` shows which units are taken. Two things on one unit give
  a black or striped picture on one card and look fine on the other. The fixed names of textures
  (`grep -n 'u32 = [0-9]*;' src/*.rs`) have to be different as well: two files that share one paint
  over each other, and nobody notices until both are at work.
- Drawing onto a sheet of its own in the middle of a picture: bind
  the old target again before `glPopAttrib`, which also brings back what that target draws to.
- Random numbers come from position and time, not from a sequence. What must repeat uses a hash.
- A varying wobbles in its last digit even if all corners carry the same number. Round it before
  `hash()` or `floor()`, or the result is noise from pixel to pixel.
- `long`, `half`, `input`, `output`, `filter` and `common` are reserved words: NVIDIA takes them as names, Mesa does not.
- `smoothstep(1.,.9,x)` is 0 for x = 1 and not 1, because the first edge is the one that gives 0.
- Noise per pixel is expensive at 2560x1600. Look things up in the wear texture where possible.
- Patterns measured in dots of the display (`gl_FragCoord`) look different with another number of
  lines. `--large` has 1440 of them, the game is played with 1600. Let the size of a dot follow the
  size of the thing on the display (`square` in `src/mist.rs`), not the height of the picture.
- `texture2DLod` in a fragment shader (so everything with `echo.glsl`) needs the line
  `#extension GL_ARB_shader_texture_lod : enable`. Without it only the slow card complains, and a
  test in `src/slots.rs`.
- What changes little over 15 cm can be worked out at the corners. For the marks of blood that is
  the shadow of people: per pixel it was half of their cost (`shaded` in `stains.vert`).
- An outline made of a formula has to return a true distance in metres, negative inside. Soft edges,
  wet rims and thickness are all read from it, and go wrong together if it is only roughly right.
- The number of a material has marks behind the point, which hall.frag takes off again: .0625 somebody wipes it
  (no floor dirt), .25 a floor of boards, .375 a floor of slabs, -.125 metal that mirrors no room.

Something is stained, too grey or too dark, and nobody knows why? In a copy of the source let the shader
show one part at a time as colour: slope, roughness, each kind of light, dirt. Put them on one page before you
guess. The first four guesses about black spots on a rug were all wrong.

## Looks

The world is a dark, wet, dirty night with neon. Black is never fully black, and white only where
a lamp is. New things get wear, rain and the light of the place. Glitch effects use cyan, acid green
and hot pink (`src/glitchink.glsl`), move in steps (`src/fault.rs`) and are over fast. The player must still see where to aim.

Blood has one colour everywhere, `crimson` in `src/crimson.glsl`: it stays red in the dark and
under a grey sky, and only bright things shine in it. Where it lies is `src/stains.rs`, how it is drawn
`src/splatter.rs`, on people `src/gash.glsl`, at the border of the picture `src/gore.rs`.

Two switches need an answer for every effect:

- **LOW** (`dev/shot` with `MODE=--low`): no lens.frag, no glow, no averaging. A simple version is
  enough, nothing at all is not.
  The one exception is Glitch: while a jump is on, `src/lowrift.rs` runs the Glitch part of
  lens.frag (`NM_LOW`) over the finished picture. What Glitch reads of the scene goes through
  `lensFrame`, because LOW hands over colours and FULL light.
- **LIGHTNING / SOFT**, `settings.flashes == false`: no flashes, no fast flicker. People choose it
  because flashes hurt them. `dev/play "calm, ..."` shows it.

## Materials

`hall.frag` draws nearly everything that was built and asks `src/surfaces.glsl` what it is made of:
one function for each kind of floor, wall, ceiling and metal. Joints, screws and broken tiles are
worked out from the place, photographs (`src/skins.rs`) give the grain, masks say where dirt lies.

- The gloss in a colour's fourth number is also a mark: below 2.5 building material, +3 plastic or
  cloth (no drill holes, no painted line), 6 and more printed paper.
- Things that move need `piece()` or `door()` from `src/hall.rs`, or their scratches stay behind.
- Stains need an outline: threshold a mask with `over`, or use `blot` and `smeared`. A mask that is
  only multiplied looks like camouflage from three metres.
- Look at it from 30 cm, from 3 m and from 20 m, and along the floor towards a lamp. Gloss that
  varies says more than colour.
- Round what goes into `hash`, normals above all. It turns the last bit of a number into another
  result, and a wall then trembles by millimetres from pixel to pixel.
- Light, dotted lines along an edge are the narrow side of a board, thinner than a pixel. Or a step
  in `lift` that is narrower than three pixels: use `rise`.

## Lamps and the air around them

- A `Lamp` of the level gets its housing, cable and glass by itself (`mount` in `src/fixtures.rs`
  chooses by form, height and place), and haze (`thickness` in `src/murk.rs` says how much there is
  where). A light that belongs to a sign or a piece of furniture goes into `SIGNS`, or a lamp hangs
  in front of it.
- Glass that follows its lamp when the power fails, a tube stutters or somebody shoots it: skin
  `GLOW` with 10 + full strength as fourth colour number (`Lit::tint`, `src/lampglass.glsl`). A
  thin glowing box without that number turns into a strip of diodes in a rail.
- `dev/shot light-` shows one of every kind. Pictures by `dev/shot` are not averaged, so haze
  has a fine pattern there that `dev/play "..., photo"` does not have.
- A shader that looks at a few places only, and at others in every pixel, adds `Steady::grain`
  to its pattern: new in every picture, so the average is smooth. Without it the pattern stays on
  the glass like dirt. For single pictures it is `None`: look several times instead (`echo.glsl`).
- The user likes how dark it is. After a change of light compare the mean brightness of about ten
  views with the old program: `magick A.jpg -colorspace Gray -format '%[fx:mean]' info:`.

## Shadows

- Lamps and fixed things: worked out at start-up (`src/bake.rs`). People and crates on their
  surroundings: rods in `src/shades.rs`. A body on itself: `src/ownshade.rs`, a small picture from the
  strongest lamp for each of the nearest six people and for the player.
- Whatever is drawn with the shader of people or of the arms needs `OwnShades::wear` first: with
  its owner, or with `None`. Otherwise it wears the shadow of the body drawn before it.
- The light of `lamps::flash` gets hard shadows from `src/flashshade.rs`, on the same texture. LOW and
  LIGHTNING / SOFT skip that, and there the flash has to look right without them.
- New kinds of moving things that should stand in the way of a flash are added in `flashshade.rs`.
- `dev/film` or two pictures of a walk show crawling stripes, a single picture does not.
- How strongly indoor floors mirror is in `FILM_MOST` and the numbers around it in `hall.frag`: from which gloss on, and how
  much more at a flat angle. Only what is in the picture can be mirrored (`src/echo.rs`).

## Things that glow

`add` blending, colours above 1. A light that people see should also light the walls: one flash at
a time goes through `lamps::flash`. It has to be called before the first wall is drawn.

## Glass

A solid of `Kind::Glass` gets its frame, print, dirt, drops and reflections by itself:
`dev/peek -s windows` lists the files. Other things made of glass take `glassLook` and `glassEdge` from
`glass.glsl`. `dev/shot glass-` shows every kind of window, `dev/shot open=...` a place without its panes.
Whoever cannot tell the two pictures apart cannot see the glass.

Side by side one always sees a difference. The honest test is blind: a script takes 40 places by
chance with `at=` or `open=`, crops the window to 480x270, and one writes down the answers before
looking at the key. It found what no round of looking had found: from 6 m on wet windows looked
open, because waves finer than a pixel average to a flat sheet. In reality they scatter light, so
whatever gets too small needs something larger that takes over (here strands of water and the band).

## The display

`src/hud.rs`, letters from `src/letters.rs`. The virtual screen is 720 high and as wide as the window.
Text about keys writes `[USE]` and goes through `Keys::spell`. Leave the middle of the picture free.

## The city outside

`dev/peek -s skyline` lists its files. `src/skyline.rs` turns a list of towers into fronts, ledges, pipes and
signs, `city.frag` works out windows, the rooms behind them and stains. `dev/shot city-` shows the best
places to look from, a passing train among them.

- The air between the towers is painted once for every picture, in small (`src/halos.rs`). Fronts and sky
  only look it up. Something new that shines goes into `Glow` of `src/cityglow.rs`: it then has a halo,
  lights the fronts around it and the wet roofs below. A pass with a camera of its own has to call
  `Halos::paint` first, or it shows the air of another picture.
- Back sides are not drawn. A single sheet that is seen from both sides needs two, one for each direction.
- Two faces that look the same way must not lie in the same plane. From 50 m away 1 cm between them is too
  little: they flicker. Let one end 4 cm earlier.
- What is thinner than 30 cm belongs into the batches `slim` or `thin`. They end where nobody sees them.
- The faces on the big screens are photographs of our own people: `tools/screens.py` renews them.

## Check

1. `dev/shot` in FULL, `MODE=--low` and `dev/slow shot`, close and from far away, in light and dark.
2. Motion: `dev/play "..., film .0167 16, ..."`, because averaging, trails and flicker only show there.
3. `dev/compare OLD_PROGRAM NAME...` for all the places that should not have changed. Below .01 nobody
   sees it.
4. `dev/bench` before and after when the effect covers much of the picture (skill measure-speed).

A black picture nearly always means a shader that did not compile. The log is in what
`dev/slow shot` prints.

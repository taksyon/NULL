---
name: build-places
description: Build or change places in NULL - rooms, houses, streets, walls, doors, windows, stairs, furniture, litter, signs, lamps, zones, people on patrol, loot, climbing routes, ducts, ropes, steam valves. Use this for anything about the level, architecture, set dressing, "make this area more believable", "add a hiding spot", "this wall looks bare", "the guard is stuck", or when a level test fails.
---

# Build places

## Two halves of everything

1. **What is solid** (`src/level.rs` and one file per district): plain boxes, lamps, people, things.
   The rules, the light and the guards' ways are worked out from these.
2. **What it looks like** (`src/fittings.rs` and one file per district): the same boxes with
   frames, pipes, bolts and dirt. It must never look open where it is solid, or the reverse.

A district has a pair of files: `src/westside.rs` (solid) and `src/westfront.rs` (look). That pair is
the best example to copy. `build` calls one small function per topic: zones, floors, rooms, light,
people, furnish, loot. Read its opening comment, it has a plan of the whole block in letters. Draw
such a plan first, with the ways through and at least one loop, then build it.

Look before you build: `dev/plan -t 0 -21 -5 -18 18` prints what stands there now, and
`dev/shot at=X,Y,Z,TX,TY,TZ` shows it.

## Measures

Metres. x east, y up, z south. People are 1.76 m tall (1.06 crouched) and 0.62 wide, eyes at 1.62.

| Thing | Size |
| --- | --- |
| Step they walk up by themselves | 0.36 |
| Ledge they can climb | about 2 |
| Door | 1.2 wide, 2.2 high |
| Passage for one, for two with a fight | 1.2, 2.4 |
| Storey in the tower, in the old houses | 5, 4 |
| Top of ducts, beams and trays above a floor (`DECK`) | 3.02 |

## Solid things

`dev/peek Level::wall` and its neighbours in `src/level.rs` show the parameters.

```rust
l.slab(Kind::Concrete, [x0, x1, z0, z1], y, thickness, &[hole]);        // floor, y is its top
l.wall(Kind::Panel, X, z, (from, to), (y0, y1), 0.2, circuit,           // along X at z
       &[door(-12., Lock::Staff), window(-52., 5., 1., 1.8), gap(13., 3., 3.), vent(16.)]);
l.put(Kind::Desk, x, y, z, V(wide, high, deep));                        // standing on y
l.stairs(Kind::Steel, foot, direction, width, steps, rise, run);
l.lamps([x0, x1, z0, z1], (y0, y1), (nx, nz), 0xffd9a3, power, reach, circuit);
l.item(Item::Ammo, x, y, z, 0);                                         // falls onto what is below
```

`Kind` decides sound of steps, sight, damage and the standard look. `Glass` breaks, needs a wall
around it, and gets its frame and dirt from the house it is in (`src/glazing.rs`). `Rail` can be
seen through, `Fitting` is drawn by whoever placed it.

- **Zones** give a place its name, echo and rain. The first one that holds a point counts, so rooms
  go before streets.
- **Lamps** need `min` and `max`: the light stops there. Keep the box a little larger than the room,
  otherwise it shines through floors or the walls stay black. Leave dark corners on purpose, this is
  a stealth game. Total light is dim and dirty, neon is the exception. Those of `Level::lamps` hang
  1.55 m below the ceiling, so no cupboard may reach up to them. Housing, cable and haze come by
  themselves (`src/fixtures.rs`, `src/murk.rs`), except for `Form::Glow` and for lamps that a room
  claims in its `houses`: draw what those shine from.
- **People**: `Spawn { role, look, route }`. A route is a list of `post(x, y, z, facing x, facing z,
  seconds, Act)`. One post with `Act::Sit` puts them on the nearest chair.
- **Clutter**: lists of `(item, x, z, direction)` in `furnish`. Heights are found by themselves,
  furniture slides to its wall. `dev/peek Piece` has the names.
- **Ceilings that hang lower than their slab** (vaults, tiles, slats, beams, thick pipes above a way) need a
  solid in `src/rooms/soffits.rs`, with the numbers the drawing uses. Otherwise whoever jumps on a girder
  looks into the hollow above them. Those solids come last in `l.w`; whatever hangs or draws things on what
  is built asks `l.built()`, which leaves them out. `src/headroom.rs` lowers the head in front of them.
- **Emergency lights** hang by the doors of the tower by themselves, wherever a piece of wall is
  left for them (`spares` in `src/fixtures.rs`).
- **Ways up**: `ROUTES` in `src/pipes.rs`, ropes in `src/lines.rs`, crawlways in `src/airways.rs`.
- **Steam**: `VALVES` and `GRATES` in `src/steam.rs`. **Notes**: `NOTES` in `src/mission.rs`.
- **Hum of machines**: `sources` in `src/listen.rs`.
- **Panes**: place and size decide which of three kinds of glass it is and how it breaks
  (`glazing::make`). Teeth and torn mesh stay only where something solid touches the edge of the pane,
  a frame that is merely drawn does not hold them.

## Rooms of the tower

Every storey has a pair of files in `src/rooms/`: `plan_*.rs` (`change`: solid boxes and lamps,
`furnish`: things) and `look_*.rs` (`draws`: your own picture of a solid box, answer true and the
plain one is left out; `build`: everything without a box), one for each of: lobby, offices, labs, archive,
garden, penthouse or under. The roof and the vault have a look of their own (`look_roof.rs`, `look_vault.rs`),
their solid parts are in the plans of penthouse and garden.

`src/rooms/joinery.rs` has what every good room needs: floors of single boards (`planks`) or slabs,
walls in panels (`Dress`, one per side of a wall), battens, books, bottles, puddles, cloth. Its `Small` gives
the bench screws, wires, rings and cables for 12 to 200 triangles. A rounded board takes 108, a rod 80, a ring
1,260, so thin parts made with those are what makes a room expensive. `--meter` counts them.

- `planks` and `slabs` are one single face each. `laid.glsl` cuts it into pieces that lie a little uneven, with
  joints that hold from afar. Real boards cost more and turn into dashes in the distance.
- Every flat face gets the trodden dirt of floors. On a table that looks like felt: add `WIPED` to its material
  (`Paint(MARBLE + WIPED, ..)`). Paper and linen are `soft`, or they get pores like concrete.
- `plain` stores its gloss plus 3 to say "not a wall". Vary the part above 3, never the whole number.
- `stemware.rs` has glasses one can see through. Other clear things go the same way, into `Builder::clear`.
- A drink, a cushion, a coin: `lathe` rounds every corner of a profile. Turn the flat part apart from the rest.

Traps with light:

- A lamp's box (`min`, `max`) has to end before the window pane, or the pane mirrors it as a bright ball.
- `Form::Glow` shines only downwards, `Form::Bulb` to all sides, `Form::Tube` is 1.4 m long and leaves a line on
  polished things instead of a dot. If your file builds the housing, let `houses` answer true for that lamp.
- What lies inside a box from `solids_for_light` stays black. Make that box a little smaller than what you draw.
- Two faces in the same plane fight for every pixel and get stripes. One millimetre between them is enough.
- Wet floor indoors is the same stone, darker and with a gloss of .07, in a ring that is merely damp. Black
  mirrors look like holes.

## Real furniture

A photographed model beats anything built by hand. `tools/extras.py` searches 8,500 free ones:

```sh
tools/extras.py look desk lamp        # a page of pictures with names and sizes: shots/extras.jpg
tools/extras.py pack ground           # assets/extras/ground.json -> assets/packed/extra-ground.ncl
```

1. Add the model to the list in `assets/extras/` that belongs to the place (ground, labs, top,
   under, street), then pack. 3000-6000 triangles for furniture, 500-2000 for small things.
2. Copy the printed lines into the table of `src/clutter.rs`, below the comment about your file.
   `Rest` says how it stands, the last word whether it is solid. Solid is for things that stop
   people and bullets, a chair does not.
3. Place it with `put` in `furnish`. It stands where you say, on whatever is below.
4. A chair that somebody sits on needs its height in `src/seats.rs`, or they sit in the air. A lamp
   whose shade glows needs a line in `Piece::shine`, and a real lamp in `change` if it gives light.
5. Look at it in the game. See-through parts (glass tops, nets) come without the glass, some models
   show a brand. Take another one then.
6. A rug gets `"relief": 0.6`, or its weave looks like a ploughed field. If a rug has black spots along its edge
   under a lamp, its edges slope outwards: `pack` levels them now, so pack an older file once more.

What no collection has, `src/carpenter.rs` builds from rounded boards, turned legs, cushions and
cables. `meeting_table` in `src/rooms/look_offices.rs` is the example, `src/rooms/office_kit.rs` has desks, cloth
walls, copiers and ceilings with missing tiles for any storey, and `laid` for floors: tiles, bands,
worn paths. A board costs 60 triangles, one with edges rounded by less than 1.6 mm only 12, a thin
rod 28, a drum with 28 sides 220, a ring 240. Count before you build something forty times. Rods
and sheets that touch a wall turn black, because they take their light from inside of it. Use a thin
`board` there. Lines narrower than 2 cm on a floor break up into dots a few metres away: draw them
as a picture instead (`mark` in `src/clutter.rs`: scuffs, cracks, spills, tape, stickers).

Whatever has writing on it (screens, papers, signs, labels) is drawn as SVG in `tools/shape_ground.py`
and bent into models there: whole desks full of work, notices, a light box. One model is one call
to the graphics card, so many small things belong into one. A piece like that has a line in
`Piece::set`: its box is mostly air, and others may stand in it. `hang` puts things on walls at any
height, they slide back to the next solid. Bare walls get slabs or panels 3 cm in front of them,
see `cladding` in `src/rooms/plan_lobby.rs`, and what hangs there has to be placed after that. In
the north corridors of the tower a duct hangs in front of the wall: nothing there above 2.6 m.

All writing in the world is English, in Latin letters: `dev/test alphabet` reads the sources. It cannot see
pictures. Look at every photographed model from close by, `tools/relabel.py` paints over foreign labels.

Painted steel with chips, scratches and stickers is a `Skin` from `tools/shape_doors.py`, painted in
metres; `tools/shape_hall.py` is the short example. The doors of the two lowest storeys are models
(`src/rooms/doorways.rs`), other storeys get them by a line in `look` there. A model that is mostly
air belongs into `Piece::no_box`, or a copy without the packed files shows a crate in its place. A
small lamp close above a smooth floor glares in it like a headlight. Hang it at 0.7 m or higher.

## Machines, cabinets and everything that carries a label

The laboratories and the archive have a kit for that. `src/rooms/gear.rs` lists every piece (what,
x, storey, z, which way it looks) and says which parts are solid, `labware.rs`, `serverware.rs`,
`custody.rs`, `passages.rs` and `stores.rs` draw them, with the tools in `parts.rs` (hinges, knobs,
hoses, pipes, bags, lofts). In a piece u runs to the right, h up and v out of its front.

- **Prints** are painted fronts, screens, labels, floors and stains: a function in
  `tools/draw_prints.py`, one run (`... look NAME` shows it, without `look` it packs), then
  `k.print(NAME, ...)`. `assets/packed/labs.npr` and `src/prints_map.rs` come from the same run and
  belong together. Without the file cabinets are plain, that has to look right, too.
- **Dirt with a cause**: `MARKS` in `look_labs.rs`. You say from where to look at a wall, and which
  way. A stain that hangs over an edge fails a test.
- Things that glow light nothing by themselves. Give the baker a `Solid` with the paint `GLOW` of
  about their size, and the wall next to them takes their colour.
- Light comes in patches. A piece of a surface whose middle lies inside a solid box stays black, so
  keep solids a little smaller than what is drawn.
- Nothing is left out when seen from behind (no culling). A thin skin such as a curtain or a hood
  needs a `back`, or its inside is lit like its outside.
- Bulbs of `Form::Glow` near a window show up in the pane as white balls. Hide them in a shade.
- Chairs and trolleys throw the shadow of a closed box unless `src/rooms/airy.rs` knows them.

## Looks

`Builder` in `src/fittings.rs`: `slab` and `brick` (boxes), `rod`, `round`, `letters`, `neon`, `sides`
(a box with a different paint per side). `Paint(material, colour, dullness)`. Useful parts exist
already in `src/westfront.rs` and `src/stacks.rs`: windows, shutters, awnings, meters, air
conditioners, curtains, laundry, pipes along a wall. Bare walls of service rooms get conduits by
themselves (`src/wiring.rs`), and below them switches, sockets, rails and notices
(`src/fixings.rs`). Litter gathers along walls and beside doors (`src/scraps.rs`). All of it keeps
clear of solids, of `l.things` and of what is in `Builder.busy`: put flat things that you hang on a
wall there, or a socket ends up on top of them.

What makes a place believable: every opening has a frame, every lamp a fixture, everything hangs or
stands on something, dirt runs down from edges, people left traces of what they do here.

## Check

1. `dev/test level nav clutter bake` in this order of likelihood. The names of the failed tests say
   what is wrong: `everyone_stands_on_a_floor_with_headroom`, `every_patrol_can_be_walked`,
   `everything_has_a_place` (something overlaps or floats, `dev/test -v` with this name lists it), `no_lamp_is_walled_in`,
   `pickups_and_controls_are_not_buried`, `stairs_connect_the_undercity_to_the_roof`.
2. When a patrol fails: `dev/play "alone, at X Y Z, way X2 Y2 Z2"` tells whether a guard can walk
   there, or how far he gets. `dev/plan -n 0 -21 -5 -18 18` draws every place he can reach. Guards
   need a passage wider than themselves, and doorways that line up with the half-metre grid are the
   safest.
   Two searches find what no fixed test does: `dev/test -v who_is_stuck` (who does not get round
   his patrol within minutes) and `dev/test -v promises` (Glitch marks that lie).
   `WIDE=.35 dev/test -v where_eyes_are_inside` lists where the eyes of the player would be inside of
   something drawn, `FROM=-1.9 PLACE="-38 -19 -30 1" dev/test -v what_hangs` draws how far things hang
   below a ceiling (`src/blindspots.rs`).
3. Walk it yourself: `dev/play "at -7 0 2, look 270 0, W 3, look 180 0, W 2"`. Try to get stuck
   between furniture. Jump, crouch and Glitch into corners.
4. Pictures from eye height, from above, and back towards where you came from, on one page.
5. New places slow every picture down. See the skill measure-speed when a view shows much more
   than before.

A new place also wants: an entry in `PLACES` (`src/cheats.rs`) to jump to, a view or two in
`src/tour.rs`, a line in the README under Places.

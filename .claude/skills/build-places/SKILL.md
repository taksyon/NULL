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

`Kind` decides sound of steps, sight, damage and the standard look. `Glass` breaks, `Rail` can be
seen through, `Fitting` is drawn by whoever placed it.

- **Zones** give a place its name, echo and rain. The first one that holds a point counts, so rooms
  go before streets.
- **Lamps** need `min` and `max`: the light stops there. Keep the box a little larger than the room,
  otherwise it shines through floors or the walls stay black. Leave dark corners on purpose, this is
  a stealth game. Total light is dim and dirty, neon is the exception.
- **People**: `Spawn { role, look, route }`. A route is a list of `post(x, y, z, facing x, facing z,
  seconds, Act)`. One post with `Act::Sit` puts them on the nearest chair.
- **Clutter**: lists of `(item, x, z, direction)` in `furnish`. Heights are found by themselves,
  furniture slides to its wall. `dev/peek Piece` has the names.
- **Ways up**: `ROUTES` in `src/pipes.rs`, ropes in `src/lines.rs`, crawlways in `src/airways.rs`.
- **Steam**: `VALVES` and `GRATES` in `src/steam.rs`. **Notes**: `NOTES` in `src/mission.rs`.
- **Hum of machines**: `sources` in `src/listen.rs`.

## Looks

`Builder` in `src/fittings.rs`: `slab` and `brick` (boxes), `rod`, `round`, `letters`, `neon`, `sides`
(a box with a different paint per side). `Paint(material, colour, dullness)`. Useful parts exist
already in `src/westfront.rs` and `src/stacks.rs`: windows, shutters, awnings, meters, air
conditioners, curtains, laundry, pipes along a wall. Bare walls of service rooms get conduits by
themselves (`src/wiring.rs`).

What makes a place believable: every opening has a frame, every lamp a fixture, everything hangs or
stands on something, dirt runs down from edges, people left traces of what they do here.

## Check

1. `dev/test level nav clutter bake` in this order of likelihood. The names of the failed tests say
   what is wrong: `everyone_stands_on_a_floor_with_headroom`, `every_patrol_can_be_walked`,
   `everything_has_a_place` (something overlaps or floats), `no_lamp_is_walled_in`,
   `pickups_and_controls_are_not_buried`, `stairs_connect_the_undercity_to_the_roof`.
2. When a patrol fails: `dev/play "alone, at X Y Z, way X2 Y2 Z2"` tells whether a guard can walk
   there, or how far he gets. `dev/plan -n 0 -21 -5 -18 18` draws every place he can reach. Guards
   need a passage wider than themselves, and doorways that line up with the half-metre grid are the
   safest.
   Two searches find what no fixed test does: `dev/test -v who_is_stuck` (who does not get round
   his patrol within minutes) and `dev/test -v promises` (Glitch marks that lie).
3. Walk it yourself: `dev/play "at -7 0 2, look 270 0, W 3, look 180 0, W 2"`. Try to get stuck
   between furniture. Jump, crouch and Glitch into corners.
4. Pictures from eye height, from above, and back towards where you came from, on one page.
5. New places slow every picture down. See the skill measure-speed when a view shows much more
   than before.

A new place also wants: an entry in `PLACES` (`src/cheats.rs`) to jump to, a view or two in
`src/tour.rs`, a line in the README under Places.

# After the tenth build: where the walls' processor time goes, 2026-12-31

Measured as in the section below (`--tour spawn. --large --stare=120 --meter --best`, programs in turns, five rounds, lowest value), load 6 to 25. RTX 4090. A whole picture of the start takes 4.1 to 4.3 ms of the processor, its walls 0.78 with 500 calls.

The question was whether lamps in a texture instead of uniforms are worth it, so that the chunks of a picture become one call. Three trial programs that draw a wrong picture on purpose gave the bounds:

| Trial | Walls: calls | Walls: processor ms | Whole picture: processor ms |
| --- | ---: | ---: | ---: |
| as it is | 500 | 0.78 to 0.82 | 4.04 to 4.29 |
| chunks on the lightmap get no lamps sent and go together | 388 | 0.74 | 4.08 |
| no chunk gets any light, only the groups of the hidden ones stay apart | 111 | 0.24 | 3.46 |
| nobody is looked for who could throw a shadow | 500 | 0.73 | |
| no bounced light is added up | 496 | 0.76 | |

What follows from it:

- Only a third of the chunks in the picture lie wholly on the lightmap (about 157 of 470). The others contain something without a place on it and are handed over with the rooms of their lamps as well. The note of the ninth build counted lists of lamps, not this.
- Everything a texture could save is the difference between the first and the third row: 0.55 ms, 13 % of the picture's processor time. Of that about 0.1 is our own sums for each chunk, which a texture needs as well, and the table has to be sent in every picture and for every mirror. What is left is about 0.3 ms or 7 %, and only where the processor is the limit.
- The price is paid by the card in every pixel of a wall: the shader would read 20 to 45 more texels (place, colour, room and business of ten lamps, the bodies nearby) in the most expensive shader there is, where the laptop cards are the limit and not the processor. That could not be measured here.
- It needs a number for every corner of 1.6 million triangles, a second version of the largest program for things that move, and the same answer to the last bit on both kinds of card. That did not fit into this round and was not begun, so nothing half-done is in the build.

Done instead, with the same picture to the last bit in 69 views and in LOW: the list of lamps of a chunk is lent to the hand-over and not copied, the lists of a call to the card are kept between calls, and the lamps somebody could stand in front of are only listed once somebody is near. Together below 0.05 ms, which is within the noise of this machine.

**Glitch in LOW** (`src/lowrift.rs`): low quality now shows the same data, letters and visitors as FULL while a jump is on, by one pass over its finished picture, instead of slices of that picture. Whole picture in LOW at 2560×1440, old and new program in turns, lowest of four rounds, load 17: `glitch-hall-2` 2.21 → 2.15 ms, `glitch-join-1` 2.86 → 2.97, `glitch-echo-1` 1.38 → 1.47. So about 0.1 ms on this card, and only for the 0.42 s of a jump. Not measured on a laptop card. The mist at the target is brighter in LOW for nothing: a few sums more in each of its pixels.

**More wires in one piece in LOW** (the bulbs over Fish Lane, the cables of the city): 19 to 20 calls more in LOW (`spawn` 1747 → 1768, `east-lane` 628 → 648), the city 0.053 → 0.059 ms of the processor and nothing one could measure on the card. FULL does not draw them.

# After the ninth build: fewer walls for nothing, 2026-12-30

Measured with `--tour NAME. --large --stare=120 --meter --best`, old and new program in turns, four rounds, lowest value of each part, while other work ran on the machine (load 5 to 35). RTX 4090. Draw calls are exact, milliseconds of the processor are good to about 0.1.

| View | Walls: calls | Walls: processor ms | Whole picture: calls | Whole picture: processor ms |
| --- | ---: | ---: | ---: | ---: |
| spawn | 631 + 287 → 510 + 253 | 0.96 + 0.08 → 0.78 + 0.06 | 1852 → 1697 | 4.42 → 4.06 |
| market | 634 + 256 → 511 + 222 | 0.85 + 0.08 → 0.73 + 0.06 | 1721 → 1564 | 3.87 → 3.73 |
| alley | 522 + 246 → 366 + 191 | 0.74 + 0.06 → 0.50 + 0.04 | 1479 → 1268 | 3.34 → 3.00 |
| lobby | 211 → 205 | 0.32 → 0.34 | 737 → 727 | 3.28 → 3.24 |

Where the calls came from: of 620 chunks in the picture of the start only 179 are in view. The other 441 are rooms that the card called hidden, and each was still handed over with its lamps on condition that it is hidden again. Chunks that lie wholly behind the walls of one plane are now left out by geometry (`src/behind.rs`), chunks in a row with the very same light go in one call, and uniforms that have not changed are not sent. 1520 views are the same to the last bit, one differs by 0.0004 in the far city when all are taken in one go and by nothing alone.

What limits it: 435 of the 606 chunks in that picture have a list of lamps of their own, so no order of drawing brings them together. Most of the hidden ones stand behind several walls with gaps (the fronts of the houses, the gate), which one plane cannot prove. The next step would be lamps in a texture instead of uniforms, so that all chunks of a picture are one call.

**Longest step of the rules** (`dev/test -v longest_step`, load 3 to 10): everybody hunts 6.0 → 2.4 ms at the speed of the test and 1.4 at the speed of the clock, everybody searches 2.5 → 1.5. The six milliseconds were glass: a pane broke next to one that lay in pieces, and the fall of the old one was worked out anew inside the step. One long way through the tower took 1.3 ms and takes 0.54.

**Thin rods in LOW** (`src/farlines.rs`): thick, pale shapes for cables and railings from 12 m on cost 70 to 75 calls, 0.10 ms of the processor and 0.07 to 0.09 ms of the card in the street (2560×1440, spawn and market).

# Ninth playtest build, 2026-12-30

2560×1600, no visible window, 240 pictures per mode, eighth build and this one in turns, three rounds, load 2 to 3. RTX 4090.

| GPU | Build | FULL FPS | LOW FPS | ROOMS FPS |
| --- | --- | ---: | ---: | ---: |
| RTX 4090 | eighth | 211, 214, 216 | 318, 317, 318 | 322, 322, 319 |
| RTX 4090 | this one | 211, 211, 208 (-2 %) | 308, 308, 306 (-3 %) | 313, 312, 312 (-3 %) |

New in FULL are shadows of bodies on themselves, shadows of explosions and fires, and floors that mirror more. The soft shadows below all small things go to the card in one call now, which saves about a hundred calls in the street and about 1 % of the processor's time there.

An older program has to be measured with the packed files of its own time (`NULL_ASSETS=/folder/packed`). With newer ones it does not know the animations, falls back to the plain arms and looks 5 to 8 % faster than it was.

# Eighth playtest build, 2026-12-30

2560×1600, no visible window, 240 pictures per mode, two rounds, RTX 4090: FULL 215, 215, LOW 310, 304, ROOMS 321, 315 FPS. That is the seventh build within the noise, although every person now has feet that are followed and every guard springs for weapon and head: 2.4 instead of 1.7 microseconds for each person in a picture.

# Seventh playtest build, 2026-12-30

2560×1600, no visible window, 240 pictures per mode, sixth build and this one in turns, two rounds, load 1.5 to 4. RTX 4090. All pixels drawn in both. Compare only within this table.

| GPU | Build | FULL FPS | LOW FPS | ROOMS FPS | ROOMS, 95 % below |
| --- | --- | ---: | ---: | ---: | ---: |
| RTX 4090 | sixth | 183, 188 | 266, 266 | 292, 303 | 4.8 ms |
| RTX 4090 | this one | 219, 214 (+17 %) | 320, 319 (+20 %) | 322, 323 (+8 %) | 4.4 ms |

The gain is processor time: the search for bodies that cast shadows stops early, the floor under a body is looked up once, and people in the light of a flashlight have fewer sides.

**Fewer pixels** (`--share`), 3840×2160, measured before the merge on a machine that was not quiet, mean of two rounds:

| Share of the width | FULL FPS | ROOMS FPS |
| --- | ---: | ---: |
| 100 % (SHARP) | 168 | 218 |
| 80 % (BALANCED) | 184 | 260 |
| 67 % (FAST, the least that AUTO takes) | 194 | 289 |
| 50 % (FASTEST) | 191 | 321 |

In the street the processor is the limit on this card (about 1900 draw calls), so pixels hardly matter there. ROOMS shows another place in nearly every picture, and its slowest ones contain the cost of getting there.

**Longest step of the rules** (`dev/test -v longest_step`), sixth build and this one: everybody hunts 22.4 → 1.9 ms, everybody searches 22.1 → 1.9, alarm in the forecourt 9.8 → 2.1. Guards look for a way one after the other now. A blast between the glass walls takes 3.2 ms. The 20 to 28 ms noted earlier were the test itself: it ran faster than the clock and waited for the threads that work out the pieces.

**The forecast of a falling claw** (`src/stray.rs`): 0.37 ms on average, 2.8 at most, every fourth step while the GRAPPLE round aims past everything.

**The start**: light takes 0.12 instead of 1.6 s from the second start on (`src/kept.rs`). Not measured with a cold disk.

# Sixth playtest build beside the fifth, 2026-12-30

2560×1600, no visible window, `dev/bench` (12 pictures per mode), one run each right after the other on an RTX 4090. The laptop of the older tables was not at hand, so compare only within this table.

| GPU | Build | FULL FPS | LOW FPS | ROOMS FPS |
| --- | --- | ---: | ---: | ---: |
| RTX 4090 | fifth | 168.2 | 236.5 | 276.5 |
| RTX 4090 | this one | 173.2 | 251.9 | 252.9 |

One short run each: differences of a few percent mean nothing. ROOMS had one slow picture more (95 % below 8.2 instead of 5.5 ms). The view through the lens and a mirror right in front of the player, who has three times as many triangles now, are not part of this.

# Fifth playtest build, on a quiet machine, 2026-12-29

2560×1600, no visible window, 240 pictures per mode, nothing else running but the desktop (load 2 to 5). RTX: the better of two runs that agree to half a picture. 890M: one run.

| GPU | Build | FULL FPS | LOW FPS | ROOMS FPS |
| --- | --- | ---: | ---: | ---: |
| RTX 5070 Laptop | third | 92.3 | 152.7 | 100.1 |
| RTX 5070 Laptop | fourth | 107.5 | 175.1 | 126.6 |
| RTX 5070 Laptop | this one | 85.2 (-21 %) | 134.2 (-23 %) | 95.7 (-24 %) |
| Radeon 890M | fourth | 51.7 | 112.1 | 60.6 |
| Radeon 890M | this one | 42.1 (-19 %) | 86.0 (-23 %) | 47.2 (-22 %) |

**This build is slower than the one before.** My goal of 90 at FULL was not reached. These are the numbers to compare with from now on.

Where the time went, in milliseconds of the graphics card at FULL: walls 3.27 → 4.59, haze around lamps 0 → 0.44, doors and other moving walls 0.25 → 0.47, small things 0.34 → 0.51, streets 0.67 → 0.83, light of lamps in the image of the puddles 0 → 0.12. At LOW it is walls (+1.2) and glass (+0.3). People, hands, shadows and corners cost what they did.

What a part of the walls costs, found by leaving it out (`dev/parts`, start / lobby): light 1.27 / 2.59, reflections 0.52 / 1.00, dirt and stains 0.44 / 0.57, depth in joints 0.28 / 0.30, worn edges 0.09 / 0.18.

What helped: ten long steps instead of fifteen short ones to find a mirror image, and three places along its streak instead of five (0.25 at the start, 0.44 in the lobby). What did not: asking only strong mirrors (0.09), leaving out faint haze earlier (nothing), letting the card choose the size of stains by itself (0.14, and wrong at the edge of an `if` on Mesa).

The start takes 7.6 instead of 4.5 seconds from the command to the end of twelve measured pictures. 2.7 of them are light and shadow of 302,000 surfaces, the fourth build had 165,000. `NULL_START=1` prints every part.

# Fourth playtest build, on a quiet machine, 2026-12-29

2560×1600, no visible window, 240 pictures per mode, nothing else running but the desktop (load 2 to 3). Third build and this one in turns, median of three pairs.

| GPU | Build | FULL FPS | LOW FPS | ROOMS FPS |
| --- | --- | ---: | ---: | ---: |
| RTX 5070 Laptop | third | 92.3 | 152.7 | 100.1 |
| RTX 5070 Laptop | this one | 107.6 (+17 %) | 174.7 (+14 %) | 126.2 (+26 %) |
| Radeon 890M | third | 45.0 | 96.2 | 53.6 |
| Radeon 890M | this one | 51.7 (+15 %) | 112.1 (+17 %) | 60.6 (+13 %) |

These are the numbers to compare with. The gain is smaller than in the two sections below, for two reasons: those ran while other programs kept both cards busy, and they came before the new quarter around the start, which stands in nearly every picture of FULL and LOW. The goals from below (140 / 220 / 150) are not reached.

Spinning on the spot (`--only=TURN`, 240 pictures, two runs): 133 FPS, slowest picture 13.5 ms. The largest parts of a FULL picture are walls (3.2 ms), streets (0.6), hands (0.6) and the averaging (0.5), out of 9.0 ms.

`dev/bench` takes 12 pictures per mode. That is enough to see whether something became much slower, but use the long run for a table: `dev/inside "target/release/null --benchmark"`.

# Round 4, second look at the speed, 2026-12-29

2560×1600, no visible window, 240 pictures per mode, third build and this one in turns. The machine was still busy (load 7 to 11). Median of three pairs of runs on the RTX, mean of two on the 890M.

| GPU | Build | FULL FPS | LOW FPS | ROOMS FPS |
| --- | --- | ---: | ---: | ---: |
| RTX 5070 Laptop | third | 76 | 151 | 97 |
| RTX 5070 Laptop | this one | 130 | 212 | 138 |
| Radeon 890M | third | 44 | 89 | 48 |
| Radeon 890M | this one | 66 | 143 | 72 |

The goals on the RTX (140 / 220 / 150) are close but still not reached on the busy machine. On the 890M all are. Spinning on the spot (`--only=TURN`), the slowest pictures took 11.4 and 11.6 ms.

What was added to the changes described below:

- **Vertices are packed.** How fast the card can read them was a limit of its own. Everything that never changes takes 52 instead of 72 bytes (`Packed` in `geometry.rs`), and the image in puddles reads only 20 (`Slim`). That image went from 0.50 to 0.26 ms on the RTX and from 0.93 to 0.38 on the 890M.
- **A photograph fully covered by a second one is not read** (`hall.frag`). Walls: 2.8 to 2.6 ms at FULL, 2.1 to 1.9 at LOW on the RTX.

Tried and dropped: asking about every block of the city on its own (1.5 ms slower on the RTX), leaving small things out when noting distances (no difference), painting hidden and visible chunks in one strict order (0.35 ms slower).

## Is it really the same picture?

All 704 pictures of the tour were compared, not 42. The section below was too kind: outside of its 42 places the pictures differ by up to .043. What it was, and what became of it:

- **Lights that flicker** (`stairs-number`, `sit-desk-side`, `garden`) are at another moment of their flicker. Their numbers are whole now.
- **Racks** had their lights and their frame in the same plane at both ends. A jagged edge showed up there (`back-vending`, `guest-astray`). The equipment now ends 1 cm earlier. The same for the lid of the memory column (`glass-floor`).
- **The city** was asked about from inside of its own blocks, where the answer means nothing, and could be left out by mistake. Repaired. A light bar of a tower hung in a room of Lethe House (`lethe-den`) and is gone.
- **Puddles** show more than before: the third build left out what only the mirrored camera sees, such as the ceiling above a wet floor (`lethe-gate`, looking down at the feet).
- **Frames and light strips** at `powder` and `duct-riser-inside` still have two faces in the same place, as before, and another one of them wins.

With and without leaving out hidden walls, 703 of the 704 pictures agree to .0007, and one to .002: just after something comes into view, a window sill can show the other of two faces in the same place for a few pictures.

# Round 4, speed with the same picture, 2026-12-29

2560×1600, no visible window, 240 pictures per mode. **The machine was busy the whole time** (load 10 to 37 on 24 threads, other programs on both cards), and single runs differ by up to a third. So the third build and this one ran in turns, four times each, and the table has the median of the four. Compare the rows with each other, not with other sections: on a quiet machine the third build reached 101 / 170 / 112 on the RTX, here only 85 / 127 / 89.

| GPU | Build | FULL FPS | LOW FPS | ROOMS FPS |
| --- | --- | ---: | ---: | ---: |
| RTX 5070 Laptop | third | 85.3 | 126.5 | 88.5 |
| RTX 5070 Laptop | this one | 111.5 (+31 %) | 161.8 (+28 %) | 120.4 (+36 %) |
| Radeon 890M | third | 37.6 | 83.8 | 43.9 |
| Radeon 890M | this one | 49.2 (+31 %) | 100.4 (+20 %) | 54.0 (+23 %) |

The goals were 140 / 220 / 150 on the RTX and 52 at FULL on the 890M. **No run on the RTX reached them.** The best single runs were 119 / 196 / 132. On the 890M single runs were between 47 and 60. Whether a quiet machine gets there has to be measured again.

## Where the time goes

Milliseconds of the graphics card. Every number is the better of two runs, each the median of 240 pictures.

| Part | RTX FULL | RTX LOW | RTX ROOMS | 890M FULL | 890M LOW | 890M ROOMS |
| --- | --- | --- | --- | --- | --- | --- |
| shadows of the moon | 0.66 → 0.28 | - | 0.60 → 0.36 | 2.38 → 0.70 | - | 2.60 → 1.27 |
| image in puddles | 0.94 → 0.81 | - | 0.09 → 0.00 | 2.59 → 1.92 | - | 0.22 → 0.00 |
| walls and machines | 5.42 → 4.02 | 5.73 → 2.83 | 5.55 → 3.46 | 10.07 → 5.67 | 6.49 → 3.92 | 8.36 → 5.46 |
| streets | 0.58 → 0.49 | 0.55 → 0.40 | 0.08 → 0.02 | 0.89 → 0.85 | 0.59 → 0.75 | 0.12 → 0.00 |
| city | 0.35 → 0.34 | 0.61 → 0.32 | 0.35 → 0.25 | 1.02 → 1.06 | 0.92 → 0.98 | 0.90 → 0.72 |
| hands | 0.42 → 0.47 | 0.34 → 0.42 | 0.61 → 0.48 | 0.80 → 0.88 | 0.63 → 0.93 | 0.94 → 0.78 |
| glow, corners | 0.71 → 0.65 | - | 0.83 → 0.74 | 1.76 → 1.75 | - | 1.86 → 1.93 |
| all parts added | 11.9 → 8.9 | 10.0 → 4.7 | 10.4 → 6.9 | 23.5 → 16.6 | 10.1 → 8.1 | 19.1 → 13.9 |

Nothing was changed about the hands, the streets, the glow or the corners. Their differences show how much the measurement itself wavers. At FULL a picture took 1674 draw calls, now 1381. The number of triangles (6.1 million) counts hidden ones that the card skips on its own.

These tables were made before the blood (`splatter.rs`) was merged in.

## What changed

- **Walls behind walls are not painted** (`hidden.rs`). The scenery is drawn twice: first only distances, then in full where it really is in front. Chunks that lie completely behind others are left out. The card decides that in the same picture, so nothing turns up late.
- **Shadows of buildings are kept.** They are drawn again only when the shadow map has moved on by 2 m. People and crates are added to a copy every time.
- **Shadows of people** are only worked out for lamps they stand in front of.
- **All scenery shares one set of buffers** (`Depot` in `geometry.rs`). That saves the processor most of the switching.
- **Towers of the city** are drawn in blocks, only those in view, and without the faces nobody can see.
- **The image in puddles** leaves out what no puddle can show, and is skipped when no road is in view.
- Names of uniforms are looked up once. Lamps are only sent when they change.

Tried and dropped: opening the puddle image only where the road lies (saves about 0.35 ms on the 890M but costs 0.3 on the RTX). Slower or no clear difference: asking the card early for its answers (makes the processor wait), leaving out faces that point away while noting distances (0.05 ms), texture lookups without explicit slopes, baking large chunks first and keeping lamp colours (light at start-up still takes 1.5 to 2 s here), and the threaded mode of the NVIDIA driver. Tried again for the ninth build on the RTX 4090, all without a gain: remembering the values already sent to each program, giving up on far shadow casters earlier, and the threaded mode once more (it is slower by a tenth to a fifth). Over 60 % of the processor's time in the street is spent inside the driver, so only fewer draw calls can help there.

## Is it the same picture? (first version)

42 places were photographed with both builds on both cards (`magick compare`, RMSE from 0 to 1; the same build twice gives up to .0003).

- Against the third build the largest differences are .0084 on the RTX and .0093 on the 890M (`glass-floor`), then `archive` with .0044 and .0051. There, two faces lie in exactly the same place, and chance decides which one shows. One added line in the third build, `invariant gl_Position`, changes them just as much.
- Against the third build with only that line, nothing is above .0012 on either card. What is left are shadows of people: whoever shades nothing no longer takes one of the eight places in the list, so now and then a shadow shows up that was missing before. Enlarged ten times it can be seen, otherwise not.
- After merging the blood, once more against `main` with that line (42 places, RTX): at most .0012.
- LOW, 12 places on the RTX: at most .0010.
- While turning (7.5 degrees per picture, 48 pictures in five places, RTX): at most .0008. Nothing appears late.
- `--legacy-geometry` has more of those faces in the same place and differs by up to .007. It differed from the normal way by .008 before.

## Measuring it again

- `--benchmark --profile-passes` prints the table of parts: time of the card, time of the processor, draw calls, triangles. It replaces nothing: `NO_AO` and `NO_SHADOWS` are still measured as well.
- `--only=FULL,ROOMS` leaves out the other modes.
- `--only=TURN` spins on the spot and prints the slowest pictures. In two pairs of runs on the RTX the slowest picture took 27.8 and 25.7 ms in the third build, 21.1 and 25.7 in this one. So turning is no worse than before, and the median is lower (17.2 and 13.7 against 11.8 and 9.4 ms), but hiccups of that size are still there. How many of them come from the busy machine is open.
- `--tour NAME --meter` prints the table for one place.

# Third playtest build, 2026-12-29

2560×1600, no visible window, one short run per row. Both builds were measured right after each other, so compare the rows with each other and not with the tables below. FULL and LOW follow the original camera path, ROOMS visits the interiors at FULL quality.

| GPU | Build | FULL FPS | LOW FPS | ROOMS FPS |
| --- | --- | ---: | ---: | ---: |
| RTX 5070 Laptop | third | 100.3 | 169.0 | 112.2 |
| RTX 5070 Laptop | second | 167.2 | 253.8 | 167.0 |
| Radeon 890M | third | 37.6 | 100.9 | 54.0 |
| Radeon 890M | second | 55.5 | 88.8 | 65.8 |

The third build adds shadows of people, reflections on floors, worn edges and a different exposure. On the 890M at FULL the largest part of the extra time is drawing the tower, about 4 ms per picture. Switching off single effects gave back 2.5 ms at most.

**Which card runs the game.** Started without further settings on this laptop, the game runs on the 890M. In a hidden window on the real desktop that gave 32 FPS at FULL, and 89 when asking for the RTX. `play.sh` therefore asks for the RTX. These two numbers were measured with timers built into the program, so they are a little low.

# Second playtest build, 2026-12-29

2560×1600, hidden window on native Wayland, one run with 240 frames per mode. FULL and LOW follow the original camera path, ROOMS visits the interiors at FULL quality.

| GPU | FULL FPS | FULL p95 ms | LOW FPS | ROOMS FPS |
| --- | ---: | ---: | ---: | ---: |
| RTX 5070 Laptop | 149.4 | 8.36 | 205.1 | 162.7 |
| Radeon 890M | 66.1 | 17.39 | 131.5 | 85.4 |

Before the back rooms, vending machines and hanging loads the same path ran at 158.2 and 70.8 FPS. Both cards stay above 60 FPS on average. The slowest frames of the 890M at FULL take a little longer than 1/60 s, so RESOLUTION or LOW is the better choice there. The market and Lethe House are not on the path. These numbers do not cover a visible window or its frame pacing.

# Patrol motion and shadow filtering, 2026-12-28

Build `01e999a551a2`, assets `73c1b86cd943`. Three hidden Wayland runs at 2560×1600 with 240 measured frames per mode. Each column reports the median of three runs. Times are milliseconds.

| GPU | FULL FPS | LOW FPS | FULL p95 | FULL median | NO_AO median | NO_SHADOWS median |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| RTX 5070 | 309.0 | 376.5 | 4.88 | 3.1 | 2.78 | 3.13 |
| 890M | 144.0 | 239.5 | 8.03 | 6.87 | 6.64 | 6.02 |

Run `nix-shell --run 'python3 benchmark.py --wayland --profile-passes'`. The extra modes disable one feature at a time. These differences estimate whole-frame impact and include clock and scheduling variation. They do not isolate GPU execution time. Directional shadows remain a larger cost than AO on the 890M. The RTX results vary between runs. Hidden rendering excludes interactive simulation and visible presentation.

# Wall Glitch, lighting and patrol rig, 2026-12-28

Build `57093dafafe4`, packed assets `73c1b86cd943`. Median of three native Wayland runs per GPU with indexed geometry, 2560×1600, 240 measured frames per preset. Hidden-window renderer timings exclude interactive gameplay and visible presentation.

| GPU | FULL FPS | FULL p95 ms | LOW FPS | LOW p95 ms |
| --- | ---: | ---: | ---: | ---: |
| RTX 5070 | 315.8 | 4.53 | 372.7 | 3.68 |
| 890M | 140.6 | 8.13 | 231.8 | 5.17 |

Compared with the indexed baseline below, FULL throughput fell 27% on RTX and 31% on Radeon. LOW fell 12% and 8%. These runs include all changes together. Measure individual pass timings next. Mean sampled RGB difference across GPUs was 0.184 / 255. All 18 Mesa offscreen comparisons passed on FULL and again with `--low --procedural`.

# Indexed meshes and equipment lighting, 2026-12-28

Build `51dee377be80`, packed asset digest `bf7b620ebf53`. Both runs use the new GGX lighting on imported equipment. Three alternating runs per geometry path on native Wayland, 2560×1600, 240 frames per preset. Table values are medians. Hidden-window rendering excludes gameplay simulation and visible presentation.

| GPU | Path | FULL FPS | FULL p95 ms | LOW FPS | LOW p95 ms |
| --- | --- | ---: | ---: | ---: | ---: |
| RTX 5070 | buffers | 432.8 | 2.6 | 423.9 | 3.04 |
| RTX 5070 | lists | 421.7 | 2.65 | 420.4 | 3.01 |
| 890M | buffers | 203.9 | 5.66 | 251.9 | 4.63 |
| 890M | lists | 198.3 | 5.69 | 257.4 | 4.65 |

The default buffer path improved FULL throughput by 2.6% on RTX and 2.8% on Radeon versus display lists. LOW changed by +0.8% and −2.1% respectively. These small changes may vary with power and thermal state. The prior wet asphalt build ran faster at FULL in a separate session. This comparison isolates the geometry switch within the current build.

Run `nix-shell --run 'python3 benchmark.py --wayland'` and repeat with `--legacy-geometry` after `--wayland`. Both record the geometry path in the history. The current indexed path produced a mean sampled difference of 0.198 / 255 between GPUs.

The [software geometry check](tools/check_geometry.py) compared 15 views in each of the full and procedural low presets. The largest frame mean difference was 0.000430 / 255. Individual rasterized edges differed by as much as 208 / 255, with at most ten color channels per frame differing by more than 16. [Equipment lighting comparison](screenshots/equipment-lighting.jpg) shows the previous lighting above the new version.

# Wet asphalt and sound update, 2026-12-28

Build `f5a10cd3fc01` embeds the sound effects. Packed visual asset digest `bf7b620ebf53`. These are the medians of three Wayland runs, each measuring 240 frames per preset at 2560×1600.

| GPU | FULL FPS | FULL p95 ms | LOW FPS | LOW p95 ms |
| --- | ---: | ---: | ---: | ---: |
| RTX 5070 | 439.4 | 2.6 | 441.7 | 2.66 |
| 890M | 221.3 | 5.12 | 283.1 | 4.2 |

Mean sampled RGB difference between the GPUs was 0.219 / 255. These hidden-window runs exclude audio, live simulation and visible presentation. Relative to the previous character pass, both Radeon presets improved, including LOW which skips the reflection pass. The measurements do not isolate the shader cost.

# Rendering checks, 2026-12-28

## The Spire, 28 December 2026

2560×1600, hidden window on native Wayland, 240 frames each. STREET is the FULL preset on the original camera path. ROOMS visits every interior viewpoint of the photo tour with all 63 characters present, at the same quality.

| GPU | STREET FPS | p95 ms | ROOMS FPS | p95 ms | LOW FPS |
| --- | ---: | ---: | ---: | ---: | ---: |
| RTX 5070 Laptop | 214 | 6.3 | 275 | 4.6 | 289 |
| Radeon 890M | 105 | 11.0 | 126 | 9.8 | 154 |

The street costs more than before (324 and 145 FPS on the last build of the approach alone): the tower, its people, glow and edge smoothing are now in the picture. Both cards stay above the 60 FPS target.

The rules, characters included, take 0.10 ms per step or 1.2 percent of one core (`cargo test --release -- --ignored speed --nocapture`). Baking the light takes 0.7 s at start-up on 24 threads. These numbers do not cover a visible window or its frame pacing.

## Character motion and leather

Build `dccf5ef375a5`, asset digest `bf7b620ebf53`. Medians from three hidden-window Wayland runs at 2560×1600 with 240 frames per preset. The benchmark tests rendering without live simulation or visible frame pacing. It does not measure the cost of playing the mission.

| GPU | FULL FPS | FULL p95 ms | LOW FPS | LOW p95 ms |
| --- | ---: | ---: | ---: | ---: |
| RTX 5070 | 402.5 | 2.81 | 460.7 | 2.38 |
| 890M | 173.5 | 7.4 | 232.0 | 5.07 |

The preceding single run measured 410.9 and 185.2 FPS at FULL on RTX and Radeon respectively. The new pass is slower in this sample. The runs do not isolate the cost of individual features. Rejecting offscreen characters preserved all 14 software capture frames byte for byte, with no clear throughput improvement in this scene. The mean sampled GPU image difference was 0.220 / 255.

# Rendering checks, 2026-12-27

The historical RTX run in bench.txt used a 611×715 drawable. It cannot establish a 2560×1600 baseline. The first sandboxed run exposed only llvmpipe. Later host runs verified both GPUs by OpenGL renderer and drawable dimensions.

## CC0 asset pipeline at 2560×1600

Build `57c84a931111`, packed asset digest `e35226d24057`. Medians from three native Wayland runs at 240 measured frames per preset. These are hidden-window rendering measurements, excluding live simulation and visible presentation.

| GPU | FULL FPS | FULL p95 ms | LOW FPS | LOW p95 ms |
| --- | ---: | ---: | ---: | ---: |
| RTX 5070 | 463.7 | 2.40 | 470.8 | 2.59 |
| Radeon 890M | 234.0 | 4.80 | 300.8 | 3.95 |

FULL throughput fell 8.3% on RTX and 18.9% on Radeon relative to the prior procedural build. Most of the change appeared in the material-only run `80951267ffb4` (467.5 and 241.9 FPS) before the props were added. The model pass `8a466764f221` measured 459.8 and 233.9 FPS. Drawing pavement after the walls gave little change. Both presets retain all 2K surfaces. The most promising next optimization is to reduce overlapping procedural and imported texture sampling, especially on the integrated GPU.

The mean sampled difference between the two GPU images was 0.218 out of 255 in each final run. [Equipment capture](screenshots/equipment.jpg) and [asset credits](assets/licenses/README.md).

## Materials and models at 2560×1600

Build `0ca062b897b7` on native Wayland, medians of three runs. Each run measured 240 frames per preset. These numbers cover scripted rendering in a hidden window. Visible gameplay also includes simulation, input and display pacing.

| GPU | FULL FPS | FULL p95 ms | LOW FPS | LOW p95 ms |
| --- | ---: | ---: | ---: | ---: |
| RTX 5070 | 505.7 | 2.13 | 542.5 | 2.23 |
| Radeon 890M | 288.5 | 4.01 | 400.2 | 2.88 |

The first weapon pass produced intermittent Radeon warnings at 245–267 FPS on FULL. Caching cargo geometry moved the next run to 284.4 FPS. Adding simulated interiors initially reduced RTX FULL to a median 330.1 FPS over three runs. Separating the glass shader from the reflection shader that discards fragments and drawing nearby towers first raised the next run to 513.4 FPS. All three final runs exceeded 500 FPS on the RTX. Mean sampled RGB difference between GPUs was 0.200 out of 255.

## Earlier Legion hardware baseline at 2560×1600

Build `eecdfed527fb` used 240 timed frames per preset. Wayland numbers are medians of five runs with that binary. X11 numbers are a single run of the same build. Each p95 entry measures frame time in milliseconds.

| Backend | GPU | FULL FPS | FULL p95 | LOW FPS | LOW p95 |
| --- | --- | ---: | ---: | ---: | ---: |
| wayland | RTX 5070 | 342.4 | 3.11 | 355.3 | 3.19 |
| wayland | 890M | 272.1 | 4.44 | 374.0 | 3.36 |
| x11 | RTX 5070 | 286.1 | 4.18 | 330.1 | 3.48 |
| x11 | 890M | 57.9 | 17.83 | 58.2 | 17.52 |

FULL is the current maximum quality. The RTX clears 60 FPS in this hidden-window renderer test. These results exclude gameplay simulation and visible compositor pacing. Native Wayland swap calls returned almost immediately. On an earlier build, omitting swaps on X11 raised Radeon FULL from 58.2 to 259.2 FPS. Presentation affects timing even though the swap call itself takes little time. Native Wayland is now preferred for the benchmark.

### Regression investigation

- Two X11 runs with turbine attributes mixed into static geometry yielded 114.1 and 114.4 FPS on RTX FULL. Separate rotor display lists restored 285.6 FPS. Resetting texture coordinates after each rotor pass prevented the next draw inheriting the rotation.
- Radeon Wayland showed depth artifacts on the facade. Requesting at least 24 depth bits reduced the sampled mean RGB difference from 5.43 to 0.152 out of 255. See [RTX capture](screenshots/RTX-5070.jpg) and [Radeon capture](screenshots/890M.jpg).
- Radeon Wayland timing warnings occurred with identical binaries. FULL ranged from 244.9 to 281.9 FPS and LOW from 351.5 to 381.5 FPS. Three repeats did not establish a sustained slowdown. Use repeated runs for comparisons.

## Software measurements at 2560×1600

These are short Mesa llvmpipe checks, 12 measured frames per mode. The raw history is in performance.jsonl. No hardware extrapolation is appropriate.

| Binary prefix | Change | FULL FPS | LOW FPS |
| --- | --- | ---: | ---: |
| c3b3a7802c6b | Fixed benchmark dimensions | 11.9 | 18.7 |
| c2a5fe2df879 | Skyline, rain and light spill | 11.9 | 18.2 |
| 172ec22ed1a1 | Cargo and guard attention | 11.9 | 18.6 |
| 1ef8df32a761 | Reuse texture storage | 12.0 | 18.1 |
| 9f98ebe09317 | Eight bloom samples | 13.0 | 18.4 |
| 187ad66a80c5 | Fixed simulation step and traversal | 13.1 | 17.9 |

LOW dipped in the last single run. Three additional pairs of runs with alternating order compared 172ec22ed1a1 to 187ad66a80c5. Median LOW stayed at 18.5 FPS for both builds. Median FULL rose from 11.8 to 13.2 FPS. Texture reuse produced identical comparison images. Cutting bloom taps from 16 to eight accounted for most of the observed FULL improvement. Hardware timing and moving-image inspection are still needed.

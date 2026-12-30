---
name: measure-speed
description: Measure and improve the speed of NULL - frame rate, slow places, hiccups, start-up time, cost of a new effect, both graphics cards. Use this before and after every change that draws much more or covers the whole picture, when something is reported as slow, choppy or hot, and before writing any number about speed into a document.
---

# Measure speed

## Measure

    dev/bench                                  # FULL, LOW and ROOMS at 2560x1600, 12 pictures each
    dev/inside "target/release/null --benchmark"   # the same with 240 pictures each, for a table
    dev/bench --profile-passes                 # also how long every part of a picture takes
    dev/bench --only=FULL,TURN                 # one or some of the modes. TURN spins: hiccups
    dev/slow bench                             # on the card inside the processor
    dev/bench --size=3840x2160 --share=67      # another display, and fewer pixels (default 100)
    LINES_MAX=60 dev/bench --only=PLACES       # 293 places indoors, the most expensive ones listed
    NULL_START=1 dev/bench --quick --only=LOW  # how long every part of the start takes
    dev/inside "cd shots && ../target/release/null --tour lobby. --meter"   # the parts of one view
                                               # --stare=40 takes 40 pictures, --large 2560x1440
                                               # --best: the fastest tenth of them, the only
                                               # number worth something on a busy machine

For one effect in a prepared view: `NULL_COST=1` with `--tour glass-row.` draws the same moment with and
without it in turns, and that stays honest on a busy machine (`src/portrait.rs`, now Glitch and glass).

The last line of `--meter` and of `--profile-passes` contains the wait for the card in its processor column.
The light of the city is kept between starts: `NULL_CACHE=off` works it out anew, `NULL_CACHE=check` does so and
compares every byte with the file.

`--meter` also works for moments with the player in them (`--tour drop-7. --meter --stare=60`), and
`NULL_COST=1` in front of it takes such a picture in turns with and without Glitch, streaks and blood.
That comparison is the one to trust when others are working on the machine.

Started by hand, without `dev/bench`, the program needs `SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy`.
Otherwise it opens a window on the user's screen, and on a laptop the wrong card draws it.

A number is only worth something when the machine is quiet. Check `uptime`: a load above 2 makes the
result useless for a table. Compare two builds in turns, old, new, old, new, at least three times, and
take the medians. Differences below 3 percent are noise.

When the machine cannot be quiet, `--meter` still helps: take turns for eight rounds or more and
compare the lowest value of each part, not the sums. Expect half a millisecond of doubt: the same
old program gave 2.5 to 3.0 ms for its walls. Rounded edges, 50,000 triangles and ten small lamps
made no difference one could measure.

What does a part of a shader cost? `dev/parts lobby. walls FILE` leaves out one part after the
other, as FILE says, and prints what each saves. It needs no new build: every line of FILE is an
exchange of text that is made while the shaders are compiled (`NULL_SHADER`, `src/render.rs`). The
same variable is handy to try out a constant: `NULL_SHADER='#define GLOW .075 => #define GLOW .12'
dev/shot spawn`. Add `--alive` to `--meter`: single photographs look for reflections four times.
While others use the machine only one thing works: both programs in turns, `--tour NAME. --large --stare=120
--meter`, three rounds or more, and of each round the mean of the quietest quarter instead of the median. The
card's own clock then repeats to about .15 ms even at a load of 40. The processor's does not.

The table at the top of `PERFORMANCE.md` has the latest numbers and how they were taken. Below it is what
was tried and did not help. Read that part before you try the same.

## What a picture costs

At 2560x1600 almost everything is work per pixel: walls with ten lamps, photographs, dirt and
shadows. So the questions are, in this order:

1. Is it drawn although nobody sees it? Walls behind walls are left out (`src/hidden.rs`), things
   behind the walls of the tower and of the houses as well (`src/screens.rs`), shadows and
   reflections have checks of their own. New kinds of things need one, too. Polished or metal
   surfaces ask for a mirror image in every pixel: 0.3 ms at the gates of the lobby, invisible.
2. Is it drawn twice? The mirror picture of the street, mirrors and shadow maps draw again.
3. Is each pixel expensive? Reading textures costs most, then noise made of formulas. Leave out what
   is multiplied by zero anyway, with an `if` around a whole block.
4. Is it many small calls? Collect them in one `Batch`. A second camera (mirrors) costs calls and
   corners as well as pixels: leaving out what it cannot see saves most (`src/outlook.rs` finds that
   out at the start), two samples instead of four and a picture a tenth smaller another tenth each.

Furniture built by hand is sorted into pieces of 7 m per storey. What is smaller than a hand belongs
into `Builder::fine` (set it to true, draw, set it back): that is only drawn within 24 m. Round
things cost most, a handle needs six sides, not twelve. `dev/test -v how_heavy_every_piece_is`
lists the triangles.

What never moves is uploaded once (`Packed`, 52 bytes a corner), what moves goes through a `Stream`.
Mark a new part with `meter::mark("name")`, and it shows up in the table.

## The processor

The rules take well below a millisecond for a hundred people. `dev/test -v thinking_time` measures it.
Start-up is mostly `src/bake.rs`, which traces the light of every lamp once and should stay below two
seconds. More lamps and larger rooms both add to it.

## Prove that nothing else changed

    cp target/release/null /tmp/old            # before the change
    dev/compare /tmp/old spawn lobby market garden lethe duct shadow mirror

It lists the largest differences first and puts the top four side by side in `shots/pairs.jpg`. Lamps
that flicker differ a little. Everything else above .003 deserves a look. An optimisation that was
"invisible" in 42 views had five visible flaws in 704, so choose many different places.

## Write it down

Into `PERFORMANCE.md`: what, how measured, load of the machine, before and after, and what was tried in vain.
Never a number you did not measure.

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
    dev/inside "cd shots && ../target/release/null --tour lobby. --meter"   # the parts of one view

A number is only worth something when the machine is quiet. Check `uptime`: a load above 2 makes the
result useless for a table. Compare two builds in turns, old, new, old, new, at least three times, and
take the medians. Differences below 3 percent are noise.

The table at the top of `PERFORMANCE.md` has the latest numbers and how they were taken. Below it is what
was tried and did not help. Read that part before you try the same.

## What a picture costs

At 2560x1600 almost everything is work per pixel: walls with ten lamps, photographs, dirt and
shadows. So the questions are, in this order:

1. Is it drawn although nobody sees it? Walls behind walls are left out (`src/hidden.rs`), shadows
   and reflections have checks of their own. New kinds of things need one, too.
2. Is it drawn twice? The mirror picture of the street, mirrors and shadow maps draw again.
3. Is each pixel expensive? Reading textures costs most, then noise made of formulas. Leave out what
   is multiplied by zero anyway, with an `if` around a whole block.
4. Is it many small calls? Collect them in one `Batch`.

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

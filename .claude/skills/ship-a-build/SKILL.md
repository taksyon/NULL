---
name: ship-a-build
description: Work on NULL side by side with other agents, merge their work, commit, publish to GitHub and prepare a build for a playtest. Use this when a task is split among several agents or takes hours, when branches have to be brought together, before any commit or push, and whenever the user wants a stopping point, a playtest build or a summary of what is new.
---

# Work side by side, publish, hand over

## Side by side

    dev/lane arms            # ../lanes/arms, a working folder and branch of its own
    dev/lane -d arms         # remove it when its work is merged

Give every lane files of its own. Put new things into new files and touch the common ones
(`main.rs`, `game.rs`, `render.rs`, `hud.rs`) with a few lines only, which call into them. That is why merging works here
at all. An agent that gets a lane needs in its task: the goal in the user's words, which files are its own,
which it may only touch lightly, and what to report: what was done, how to see it, names of the
views, notes for merging, changed packed files, test result, open problems.

All scripts in `dev/` wait for each other (`dev/slot`), so several lanes can build and draw at the
same time. Only `dev/bench` needs the machine for itself.

## Merge

1. `git merge main` in the lane first, then the lane into the common branch.
2. Read both sides of every conflict, and the notes of whoever made them. Two lanes often solve the same
   thing differently: keep one, whole, not half of each.
3. A merge without conflicts can still be wrong. Typical: two things on one texture unit, two options in
   one line of the menu, lists with fixed numbers (`NOTES`, `ROUTES`, `PLACES`), something new drawn before
   the averaging that belongs after it, two animations that never met.
4. Every lane writes `docs/agents/MAP.md`, so it is in conflict each time. Never solve that by hand:
   `dev/peek -m && git add docs/agents/MAP.md`.
5. Packed files are not in git. Take the ones that belong to the code of that lane.
6. `dev/test`, then `dev/compare` with the build before, then films of the two things together.

## Publish

Every stable state goes to GitHub at once: it compiles, all tests pass, nothing is half finished.

    dev/publish MESSAGE_FILE

It runs the tests, looks for private words, makes one commit on main, pushes, and brings the project folder up
to date. The message says in plain words what a player notices, then what changed inside. Never push
with force, never push another branch.

The repository is public. `private-words` in the `.git` folder lists what must not get out, and the script
refuses to work without it.

## Hand over a playtest

A person will spend an hour with this build, so nothing in it may be half done.

1. No new features after the stopping point was announced. Merge, test, repair.
2. Pictures in FULL, `MODE=--low`, `MODE=--procedural` and with `dev/slow`, films of what is new, `dev/bench` on a
   quiet machine, one start through `./play.sh`, and a fresh clone that builds and passes its tests.
3. README (controls, places, known limits), ROADMAP (where things stand), PERFORMANCE.
4. Publish, and see that the project folder holds exactly this build.
5. The report: short, for each wish of the user how to try it, then what is new beyond that, then what nobody has
   judged yet (feel, sound, difficulty) and what is known to be wrong. Old quicksaves that no longer load
   belong in there as well.

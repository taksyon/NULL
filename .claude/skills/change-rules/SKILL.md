---
name: change-rules
description: Change how NULL plays - movement, controls and keys, blade, launcher rounds, powers, upgrades, options, guards and their senses, doors, alarms, objectives, saves, test functions. Use this for every gameplay feature or bug in the game, even a small one, because it says which files a change has to touch, how one simulation step is ordered, and how to prove the result with a script and a test.
---

# Change the rules of the game

## How a step works

`Game::tick` in `src/game.rs` runs 120 times per second and calls one topic after the other:
doors and lifts, the player, holds and throws, cameras, people (`minds`), projectiles, fire and
water, conversations. `dev/peek Game::tick` shows the order, and it matters: whoever acts later sees what
happened before in the same step.

- `dt` is the player's time, `delta` the world's. Overclock makes `delta` smaller. Whatever belongs
  to the player uses `dt`, everything else `delta`.
- `level()` is the place as it was built and never changes. `Game.w` are its solids now, with open
  doors and broken glass. `g.scene()` adds crates.
- Damage to people always goes through `strike`, sleep through `subdue`, damage to the player
  through `wounded`. Statistics, armour, blocking and sounds hang on those.
- Names that mislead: `attack(true)` is the blade, `choke()` SUBDUE. FIRE is `fire()`
  (`src/trigger.rs`): it puts the arm out, and the round leaves a moment later by `attack(false)`. A test
  that is about the key calls `fire()` and steps on, one that is about the round calls `attack(false)`.
- `self.say("...")` shows a line, `self.sounds.push(Cue::...)` plays a sound,
  `self.noise.push((place, metres))` is what guards hear. A sound alone alerts nobody.
- Nothing here may ask for the picture, the frame rate or the real time. Animation reads the rules
  and never feeds back.

## Where to put what

| New | Touch | Watch out for |
| --- | --- | --- |
| State of the mission | a field in `Game` (`src/main.rs`) inside `data!`, and its start in `Game::new` | saved by itself. Old quicksaves stop loading, which is fine during development |
| A field in `Motion`, `Look` or `Glimmer` | its line in the hand-written format as well (`src/main.rs`, `src/glimmer.rs`), and a new name for the shape | these three are not written by `data!`. Forgotten, it is lost on loading, and only `saves_in_the_middle_of_everything` notices |
| A list with one entry per lamp, valve, car | also a line in `Game::sound` (`src/settings.rs`) | otherwise a save from another build crashes later |
| A key | `ACTIONS` in `src/keys.rs`, then `Game::key` for a tap or `keys[...]` in the step for holding | the README table. Texts write `[USE]`, never a letter: `Keys::spell` puts in the player's own key |
| A launcher round | `AMMO` and a constant in `src/main.rs`, `ROUND_COLORS` in `src/render.rs`, `ROUNDS` in `src/cheats.rs`, effect in `round_hit` or `attack` of `src/combat.rs` | the test `darts` goes through all rounds |
| An upgrade | the same position in `Upgrade` and `UPGRADES` (`src/abilities.rs`), then `self.has(Upgrade::X)` | the first five belong to the five powers |
| An option | field, `line`, `adjust`, reading and writing in `src/settings.rs`, and `LINES` | the menu page has room for hardly any more |
| A test function | `src/cheats.rs`, page TESTING | must say on the display that it is on |
| A goal, a note, an ending | `src/mission.rs` | notes are found by number: `NOTES` and `Item::Note` in the level |
| A line that is spoken | `assets/script.txt`, `src/chatter.rs` | see the skill make-sounds |

Lists have their length in the type, so the compiler finds most of what you forget.

## Guards

`src/ai.rs`: `perceive` fills `alert` from sight and sound, `decide` turns that into a `Mind`,
`behave` acts on it. They know only what they saw, heard or were told. `src/nav.rs` finds ways,
`src/hunter.rs` and `src/protector.rs` are the two special opponents, `src/crowd.rs` the people in
the street. Change a number before you write a new rule: `Role::stats` for one kind of guard
(speeds, sight, damage), `CHASE`, `SPOTS`, `LOOK` and `GIVE_UP` in `src/ai.rs` for how long they
fight on and search.

- Losing the player: 2.5 s, then six places nearby, about half a minute in all. Raise `SPOTS` and
  `GIVE_UP` together, or the other one ends the search.
- After the first alarm (`Game::heat` above 0) a noise leads to a full search, not to a quick look.
- `speak` drops a line when the same person spoke within the last three seconds. Never time
  anything by what is said.
- Two to five guards in one fight are a team (`src/teamwork.rs`, `Game.team`, `Guard.duty`). `muster` shares
  out the parts ten times a second, `play_part` acts on them, and nobody sets off before he has called it out.
  All of them work with the place where one of THEM last saw the player, never with where the player is.
  `team.off = true` gives the old guards, each for himself, to compare with.
- One search for a way per step for the whole team, or the longest step grows. Doors and stair landings come
  from `gates()`, found once at the start.
- How hard are they? `GAMES=16 dev/test -v duel_against` lets three kinds of player fight 1, 2, 3 and 5 guards, with
  `ALONE=1` in front the old way. `dev/test -v one_fight_told` tells one of those fights line by line
  (`src/duel.rs`). `dev/test -v who_gets_caught` walks through the whole mission.
- Noises come from the player's doings only. A door that a colleague opens is silent for them
  (`Door::ours`), and new things that move by themselves need the same thought.

## Prove it

1. Script: `dev/play "alone, guard 3 me, wait 2"` tells what the guard does, in seconds. Play
   the odd cases too: in midair, crouched, carrying a body, during another animation, with 0 Flux.
2. Test, next to the code. `arena()` is an empty plain with one sentry, `run(&mut g, 0.5)` lets
   time pass (`dev/peek tests::arena`). Ways are still those of the real level, so a test in which
   somebody walks farther belongs on the real street. When keys matter, copy the player with ten fingers from
   `src/moves.rs`: every press goes through the real key table.

   ```rust
   #[test]
   fn a_guard_wakes_up_when_the_glass_next_to_him_breaks() {
   ```

   A new file with tests is declared in `src/main.rs`, or in `src/render.rs` when it uses the
   scripted player (`Rehearsal`), which lives there.

3. `dev/test`. Some tests walk from the street to the roof with real keys and find what no script
   thinks of.
4. After a larger change let somebody without a plan play for hours (`src/stress.rs`):
   `GAMES=60 LONG=240 FIRST=0 dev/test -v hours_of_play` prints what broke and which keys led there,
   `dev/test -v saves_in_the_middle_of_everything` whether a loaded game goes on in exactly the same
   way, `dev/test -v longest_step` which single steps take too long. FIRST chooses other games. These tests are switched off
   and run only with `-v`.
   Two searches in `src/meetings.rs` print their worst findings: `ONLY=ladder dev/test -v where_two_keys_meet`
   (every pair of keys within a tenth of a second in 24 situations; all of them take 90 s) and
   `dev/test -v what_everybody_makes_of_it` (blade, spike, SUBDUE and Impulse at everybody; 4 minutes).
   `src/missions.rs` plays whole missions, with `-v` also what the display says on the way. New states belong into `prepare` and `busy` of stress.rs,
   or nobody ever tries them.

## Traps

- A tap that comes a moment too early or too late should still count. The blade, the jump and the
  drop kill each remember a press for a few hundredths of a second (`jump_buffer`, `asked`). The blade is also remembered for the
  first moment after a shot (`KICK` in `src/trigger.rs`). Whatever takes the hands away has to clear `asked`, or a cut comes out of nowhere.
- An action that starts must know what it interrupts. Look at `drop_everything` in
  `src/cheats.rs`: it lists all the things hands and feet can be busy with.
- Anything that lasts needs an end for every case: death, menu, loading, falling out of the world.
- Balance lives in constants with a comment. Keep the reason there when you change the number.

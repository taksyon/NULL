# NULL: notes for agents

A first-person stealth game with an engine of its own: Rust without any crates, SDL2 for the
window, OpenGL with GLSL 1.20. One mission: a rainy street, a tower, the man on top.

The source is about 1,900,000 tokens. Look things up instead of reading files, and let the game
show what a change does. The scripts in `dev/` do both. They run from anywhere, find the
compiler themselves (nix-shell) and need no window.

## Look up

| Question | Command | Tokens |
| --- | --- | --- |
| Which areas are there? | `dev/peek -s` | 100 |
| Which file is about it? | `dev/peek -s sound rope`: an area, or every line of the map with the word | 50-900 |
| Where in the code is it? | `dev/peek -w rain puddle` | 450 |
| Why is it made like that? | `dev/peek -i pipes cuts`: opening comments | 250 each |
| What is in a file? | `dev/peek src/pipes.rs` | a tenth of the file |
| One function, type or constant | `dev/peek blade_hit Shot Guard::up` | its own size |
| Which state is there? | `dev/peek Game.climb`: fields whose name contains it | 30 |
| Who uses it? | `dev/peek -u next_cut` | 30 up |
| What stands where? | `dev/plan -t 0 -12 12 -12 20`: floor plan in letters | 900 |
| Where can guards walk? | `dev/plan -n 10 -19 19 -71 -33` | 600 |
| Which recordings are there? | `dev/peek -b metal` | 100 |

Read a whole file only when you are about to change most of it. Never worth it:
`performance.jsonl`, `assets/*.json`, `src/tour.rs`, `src/portrait.rs` (use `dev/shot -l WORD`),
and `PERFORMANCE.md` unless the job is speed.

## Try out

| Changed | Cheapest proof |
| --- | --- |
| Anything | `dev/check` (10 s), then `dev/build` (30 s), which everything below needs |
| Rules, movement, guards | `dev/play "alone, guard 2, V, wait 1"`: real key presses, one line of text per step |
| How something looks | `dev/shot spawn at=0,1.6,19,0,2,-30`, then look at `shots/sheet.jpg` |
| How something moves | `dev/film hands-cut-a 0.0167 16`, then look at `shots/film.jpg` |
| A shader | the same once more on the slower kind of card: `dev/slow shot spawn` |
| Only the inside, not the look | `dev/compare OLD_PROGRAM spawn lobby` |
| Speed | `dev/bench`, with nothing else running |
| Loading, menus, order of set-up | `dev/start` (10 s): the only one that opens the game as a player does |
| Before every commit | `dev/test` (60 s): all tests, prints only what failed |

A page of pictures costs about 1,500 tokens whether it holds one or sixteen. So collect what you
want to see on one page and enlarge a detail with `dev/crop`. `dev/play` without pictures costs
40 tokens a step.

Every step sends the whole conversation again. In a trial with two long tasks that was 95 % of all
tokens. So put several look-ups into one command, put change, build and proof into the next, and
begin a new task with a fresh agent instead of a full one.

## How it hangs together

- `Game` (`src/main.rs`) is everything that changes. `Game::tick` (`src/game.rs`) is one step of
  1/120 s: doors and lifts, the player, people, projectiles, then fire and water. `level()` is the place as
  built, `Game.w` its solids at this moment.
- `render.rs` reads `Game` and never changes rules. Its opening comment has the order of a picture.
- Rules send a `Cue`, `src/audio/cues.rs` says what it sounds like.
- Metres. x is east, y up, z south, so north is -z. `yaw` 0 looks north, 90 east. The street
  starts at (0, 0, 19), the storeys of the tower are at 0.3, 5, 10, 15, 20 and 25.
- `tools/` turns free assets into `assets/packed/`, 1.6 GB that are not in git. `./get-assets.sh`
  fetches them from a release. Without them the game runs with a plain look, and the tests that
  examine them are skipped.

## Rules

- No crates, no downloads while building.
- Rules must not depend on drawing, frame rate or the real clock. That is why tests and
  `dev/play` can be trusted.
- State goes through `data!` (`src/store.rs`), so that it is saved and loaded by itself.
- Shaders have to compile on Mesa too. LOW quality and the option LIGHTNING / SOFT
  (`settings.flashes == false`) need their own answer to everything that glows or flickers.
- Comments explain why, in plain words that a curious player can follow. The first sentence of a
  file becomes its line in the map, so it has to say what the file is about.
- Behaviour that can break gets a test with a sentence for a name.
- The repository is public. No names, addresses or home folders in files and messages.
  `dev/publish` puts a finished state there and refuses anything else.
- Assets only with a free licence (CC0, CC BY, MIT), sounds only CC0. Credits are in
  `assets/licenses/README.md`.

## Skills

Recipes and traps for each kind of work, in `.claude/skills/NAME/SKILL.md`. Read the one that fits
before you start, it is shorter than finding out.

| Skill | When |
| --- | --- |
| `see-the-game` | Try out, photograph, film or reproduce anything |
| `change-rules` | Controls, powers, weapons, guards, upgrades, options, saves |
| `build-places` | Rooms, buildings, props, lamps, patrols, climbing routes |
| `animate-bodies` | The arms in front of the camera, weapons, people, head movement |
| `draw-things` | Shaders, effects, light, the display |
| `make-sounds` | Recordings, cues, voices, background noise |
| `measure-speed` | Frame rate, start-up time |
| `ship-a-build` | Parallel work, merging, publishing, handing over a build |

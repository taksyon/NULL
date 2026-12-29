# NULL  /  The Spire

**Mission 01 · A Debt of Memory · 2189**
Director Elias Voss sold the district's memories. Get into his tower, stop him, get out.

![The unclaimed vault, a street camp, the approach, the garden, the atrium and the start of the mission](screenshots/playtest-2.jpg)

## Play

    ./play.sh

That is short for `nix-shell --run 'cargo run --release --offline'`. The bundled `./null` is still the old release.

Use `./play.sh --low` on slower machines, or lower RESOLUTION and switch HIGH QUALITY off in the options. If the mouse is not captured under Wayland, try `SDL_VIDEODRIVER=x11 ./play.sh`.

On other distributions: Rust 1.85 or newer, a C linker, SDL2 and libGL, then `cargo run --release --offline`.

Quicksaves of older builds no longer load. Options carry over.

## Controls

Every key can be changed under CONTROLS in the pause menu. Menus and the upgrade screen also work with the mouse.

| Input | Action |
| --- | --- |
| WASD, mouse | Move, look |
| Space | Jump. Hold with W to climb |
| Shift, C | Sprint, crouch. Both to slide |
| Z, X | Lean |
| Right mouse | Hold to aim Glitch, release to go. A chevron shows a ledge you will climb |
| Left mouse | Fire |
| Q or wheel | Change round |
| F | Blade |
| Middle mouse or Alt | Block. Tap to parry |
| G | Subdue from behind |
| F or G near an edge | Drop onto somebody below, or pull somebody down from above |
| E | Use, take, carry |
| 1 to 5 | Glitch, Overclock, Ghostwire, Impulse, Blackout |
| Tab, J | Upgrades, objectives |
| V, B | First or third person, other shoulder |
| F5, F8 | Quicksave, quickload |
| F9, F10, F11 | Quieter, louder, fullscreen |
| Esc | Pause. R restarts from the pause menu or after the end |

## The mission

Only finding Voss, dealing with him and reaching the east landing pad are required.

**Ways in**

- The front doors, past the guards or as a customer (see below).
- The station stairs in the west alley, then under the tower through the generator hall.
- The ledges of the glass front, one storey at a time.
- The scaffolding on the east side, or the roof of Lethe House and its crane.
- Up the approach, through the vault and over the bridge into the gardens.

**Two endings.** Kill Voss. Or find three pieces of evidence, broadcast them from the archive core, put him to sleep and sever his link.

## Worth trying

**Above**

- Ducts, beams, cable trays, pallet racks and hanging loads. The lamps hang below them, so whoever sits up there is in the dark.
- Four heavy loads on cables. Cut the cable with the blade or a spike, or take the power from the magnet, and it lands on whoever is below. Impulse makes them swing, and you can ride them.
- The crane on the roof of Lethe House, and the gondola that hangs from it.

**People**

- The card between the candles in front of the tower. With it you are a customer, as long as you walk and stay out of staff areas.
- Standing in a crowd while nobody is looking for you.
- Listening. Conversations mark things on the map. Sleeping people remember things.
- The Retriever in the lab. He follows where you walked. Water breaks the trail.
- The Protector at Voss's side. He jumps the way you do.

**Things that react**

- Breakers and the generator. Without power there is no light, no cameras and no lifts, and sealed doors let go. Someone will come to repair it.
- Fire spreads and sets off sprinklers. A fire alarm opens the staff doors, empties the offices and sends Voss to the panic room.
- Extinguishers. A white cloud hides you.
- Steam valves, car alarms, bottles, cans and vending machines. The third kick is free.
- SHOCK rounds and water, also under a sprinkler. A bottle held into a flame.
- Lamps. The LIGHT bar shows how visible you are, thunder hides loud noises.

**Places**

- Lethe House across the street, where you once lived.
- The rooms behind the north corridor on every floor.
- Notes. They give away routines, routes and one room that is not on the plans.

Blueprints and crystals pay for 28 upgrades. Wren on the radio can be switched off in the options.

Saves and options are in `~/.config/null`.

## How it is built

Rust without any crates. SDL2 opens the window and OpenGL draws. Every file starts with a comment that says what it is for. Good places to start reading:

| File | Contents |
| --- | --- |
| `src/main.rs` | All state of a mission, in one struct |
| `src/game.rs` | One step of the simulation, 120 per second |
| `src/level.rs`, `src/homes.rs` | The tower and Lethe House as boxes, lamps and people |
| `src/backrooms.rs`, `src/clutter.rs` | Furniture, and what lies around |
| `src/ai.rs`, `src/nav.rs`, `src/crowd.rs` | What characters notice, decide and how they walk |
| `src/hunter.rs`, `src/protector.rs` | The two special opponents |
| `src/abilities.rs`, `src/glitch.rs`, `src/combat.rs` | Powers and fights |
| `src/world.rs` | Power grid, doors and devices |
| `src/blaze.rs`, `src/sprinkle.rs`, `src/steam.rs` | Fire, water and steam |
| `src/loads.rs`, `src/toss.rs`, `src/vending.rs`, `src/motor.rs` | Hanging loads, bottles, vending machines, cars |
| `src/chatter.rs`, `assets/script.txt` | Conversations, Wren and memories |
| `src/fittings.rs`, `src/outfit.rs`, `src/rigging.rs` | Turn boxes into desks, racks, stairs and cranes |
| `src/bake.rs` | Shadows and bounced light, computed at start-up |
| `src/hall.rs`, `src/post.rs` | Drawing the tower, glow and smooth edges |
| `src/actor.rs`, `src/motion.rs` | Animated people |
| `src/hero.rs`, `src/poise.rs`, `src/arsenal.rs` | The player's body, coat, arms and weapons |
| `src/audio.rs`, `src/listen.rs` | Mixer, reverb, music, and what is audible where |

### Checks

| Command (inside `nix-shell`) | What it does |
| --- | --- |
| `cargo test --release --offline` | 206 tests, including walks from the street to the roof with real key presses |
| `python3 tools/tour.py FOLDER [NAME ...]` | Photographs the level. `roam=SEED` picks random places. Needs ImageMagick |
| `python3 benchmark.py` | Tests, then measures both graphics cards. See [PERFORMANCE.md](PERFORMANCE.md) |
| `cargo run --release --offline -- --sound-check` | Plays the main sounds |

## Known limits

- One mission. Collision uses upright boxes, so crates do not tumble.
- The coat passes through walls and furniture. In first person no arms are shown while carrying a body.
- In third person the launcher always glows cyan, whatever is loaded.
- Lamps cast shadows from scenery but not from people indoors. People have soft contact shadows instead.
- Floors show an approximate reflection. Only the wet street and the nearest mirror have a real one.
- Explosions and muzzle flashes light up a room, but cast no shadows, and only one at a time.
- Voices are synthetic. They were checked by speech recognition, not by ear.

## Credits

Materials, models, recordings, voices and people come from free libraries. See the [credits and licences](assets/licenses/README.md) and the [asset pipeline](assets/README.md). See the [roadmap](ROADMAP.md) for what is next.

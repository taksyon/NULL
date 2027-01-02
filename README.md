# NULL  /  The Spire

**Mission 01 · A Debt of Memory · 2189**
Director Elias Voss sold the district's memories. Get into his tower, stop him, get out.

![Market Row in the rain: a noodle shop with its menu, stalls under neon signs, Lethe House behind them](screenshots/hero-market.jpg)

| | |
| --- | --- |
| ![The street where the mission starts](screenshots/hero-street.jpg) The street where the mission starts | ![The alley behind the pump works](screenshots/hero-alley.jpg) The alley behind the pump works |
| ![People living in the closed Meridian station](screenshots/hero-station.jpg) People living in the closed Meridian station | ![The gates in the lobby of the tower](screenshots/hero-lobby.jpg) The lobby of the tower |
| ![A laboratory with a memory chair](screenshots/hero-laboratory.jpg) Where memories are taken out | ![Director Voss in his study](screenshots/hero-study.jpg) Director Voss in his study |

All seven are straight from the engine, without the display. And this is some of what the ninth playtest build adds:

![Two swift cuts, a shot from the wrist, rolling over with a guard after a fall, the lens as a scope, the director at his shelf and at his desk, and people mirrored in the floor of the lobby](screenshots/playtest-9.jpg)

## Play

    ./play.sh

That is short for `nix-shell --run 'cargo run --release --offline'`. The bundled `./null` is still the old release.

On a laptop with two graphics cards `play.sh` asks for the NVIDIA card. If the picture stays black, or for a long battery, use the built-in one: `CARD=built-in ./play.sh`.

`./play.sh --rich` starts with enough credits, crystals and blueprints to install every upgrade. Good for trying things out.

RESOLUTION in the options starts at AUTO: it draws fewer pixels only while the card is too slow for your display, and fills in the rest from the pictures before. SHARP always draws all of them, BALANCED, FAST and FASTEST ever fewer. Use `./play.sh --low` on slower machines, or switch HIGH QUALITY off. If the mouse is not captured under Wayland, try `SDL_VIDEODRIVER=x11 ./play.sh`.

On other distributions: Rust 1.85 or newer, a C linker, SDL2 and libGL, then `cargo run --release --offline`.

Quicksaves of older builds no longer load. Options carry over.

The first start of a build works out the light of the city and keeps it in `~/.cache/null` (at most about 150 MB, safe to delete). Every later start is a second and a half shorter.

### A fresh copy from GitHub

    ./get-assets.sh

The models and textures are too big for git. This fetches them from the [release](https://github.com/taksyon/NULL/releases/tag/playtest-9) that belongs to this version (678 MB), checks them and unpacks them into `assets/packed` (1.7 GB). Once is enough. After an update run it again: it only downloads when something has changed.

Without these files the game builds, starts in a plain look and says so. [assets/README.md](assets/README.md) explains how they are made from free sources.

### Windows

`dev/windows` builds the game for 64-bit Windows from Linux and packs the program, SDL2 and all models into `target/NULL-windows.zip` (about 920 MB). Unpack it anywhere and start `NULL.exe`. So far this build has only been run with Wine, not on a real Windows machine.

## Controls

Every key can be changed under CONTROLS in the pause menu. Menus and the upgrade screen also work with the mouse. FIELD OF VIEW is the first line of the options.

| Input | Action |
| --- | --- |
| WASD, mouse | Move, look |
| Space | Jump. Hold with W to climb. With the upgrade AIR STEP: keep holding to jump again in midair, or press twice |
| Shift | Sprint |
| C | Crouch, and again to stand. While sprinting: slide; pressed again in a slide: stop it in a crouch. Held through a sprint jump with Shift and W: land in a slide |
| Ctrl | Crouch for as long as you hold it |
| Q, E | Lean left, right |
| F | Use, take, carry |
| Shift held, and the wheel | Look closer through the lens in the mask, up to eight times. You walk while it is open, and its middle is the crosshair: rounds land where it points. The glass darkens for an explosion. Letting go of Shift folds it |
| X | Blade. Keep a steady beat of three a second, and six cuts in six directions flow into each other. Pressed during a shot, it follows at once. Close behind somebody who suspects nothing: an assassination, in one of six ways |
| G | Subdue from behind |
| X or G near an edge | Drop onto somebody below, or pull somebody down from above |
| X or G at any moment of a fall | Land on whoever can be reached. From more than 3 m up, G rolls over with them, which takes a second and a half. If there is nobody, X ends the fall with a cut along the ground |
| Left mouse | Fire: the fist goes out at the target and the round leaves as it closes, a fifteenth of a second later, or at once through the lens. Hold it for the ARC. While you carry somebody: hold, then let go to throw them |
| R or wheel | Change round. While Shift is held the wheel belongs to the lens |
| Middle mouse or Alt | Block. Tap to parry |
| Right mouse | Hold to aim Glitch, release to go. A chevron shows a ledge you will climb |
| Tab, J | Upgrades, objectives |
| T, B | First or third person, other shoulder |
| F5, F8 | Quicksave, quickload |
| F6, F7 | Narrower, wider field of view |
| F9, F10, F11 | Quieter, louder, fullscreen |
| Esc | Pause. R restarts from there, and asks first. After the end it restarts at once |

### Test functions

| Key | What it does |
| --- | --- |
| F1 | God mode. Nothing hurts, and a fall out of the world puts you back. Guards still see you |
| F2 | Noclip. WASD flies where you look, Space up, C or Ctrl down, Shift fast, the wheel changes the speed. Switched off inside a wall, it puts you in the nearest free place |
| F3 | Refill health, Flux, rounds and car batteries. Also brings you back after death |
| F4 | Guards, cameras and machines ignore you |

TESTING in the pause menu has these and more: endless Flux and rounds, the speed of time, all upgrades, credits, killing or waking the guards around you, and 35 places to jump to. A small label in the upper right corner names what is on. A quicksave keeps the switches, and a load never turns one off. A new game ends them, unless KEEP FOR A NEW GAME is on. The code is in `src/cheats.rs`. F1 to F4 cannot be moved to other keys.

**Powers**

| Power | Key | Mouse |
| --- | --- | --- |
| Glitch | 1 | Right button, with aiming |
| Overclock | 2 | Tap button 4 |
| Ghostwire | 3 | Hold button 4, or press button 6 |
| Impulse | 4 | Tap button 5 |
| Blackout | 5 | Hold button 5, or press button 7 |

Buttons 4 and 5 are the two by the thumb. Holding means a quarter of a second, and a thin line over the icon shows it.

**The grapple**, a round of the launcher

A sign at the crosshair says what the claw would do. On the line: W pulls you up, S lets you down, A and D swing, Space leaps off with all the speed, C lets go. It also fetches crates, crystals and people.

A shot past everything is not lost. The claw falls, and takes hold of the first thing it lands on: a roof, a railing, the street, somebody's shoulders. The line lies over the edges in between, and the pull follows it. The sign says so before you shoot, and a ring marks the place. Fire again or C calls the claw back while it falls. If nothing holds, it comes home and costs nothing.

**The grand piano** in Voss's living room

F sits down, F or Esc stands up. The lowest row of letters and the one with Q are the white keys, the rows above them the black ones, by position on any keyboard. Space is the pedal, the wheel changes the octave, up and down how hard you strike. Your own hands play: the lower rows are the left one, the upper rows the right one. People hear it.

**Radios**, fourteen of them, from the noodle kitchen to the terrace of the penthouse

F turns the dial: four stations, then off. A radio you have touched is loud. Within six metres of it nobody hears your steps, and guards come to switch it off. An EMP round silences it. Close to one, the music of the city steps back.

**MOTH**, an arcade machine in the covered arcade on Market Row

F steps up, F or Esc steps back. Space starts. WASD flies, Space folds the wings. Drink the light of the one lamp that burns before the cold wins, and keep away from the bats. The first record is worth a neural shard.

## The mission

Only finding Voss, dealing with him and reaching the east landing pad are required.

**Ways in**

- The front doors, past the guards or as a customer (see below).
- From the start to the forecourt: through the lit underpass at the end of the street, or around it on either side.
- The station stairs in the west alley, then under the tower through the generator hall.
- The ledges of the glass front, one storey at a time.
- The scaffolding on the east side, or the roof of Lethe House and its crane.
- Over the roofs around the start, a storey at a time, through the vault on the terrace and over the bridge into the gardens.

**Two endings.** Kill Voss. Or find three pieces of evidence, broadcast them from the archive core, put him to sleep and sever his link.

## Worth trying

**Above**

- Ducts, beams, cable trays, pallet racks and hanging loads. The lamps hang below them, so whoever sits up there is in the dark.
- Pipes, cable bundles, ladders and chains with bright steps of bare steel. Walk against one to climb it. Jump against a steel rope from below to ride down on it.
- The ventilation. Two shafts connect the storeys, crawl ducts lead through walls. Openings have a worn, bright edge.
- Dropping onto somebody from up there, with X to kill or G to knock out. From high up the quiet way is the slower one: you tackle them, roll over together, push them off and get up, and until then anybody can see and shoot you. Early or late, the fall bends towards whoever is under the crosshair. A second person right beside the first gets a spike.
- Throwing a body off a roof, over a railing, through a pane, down the stairs or at a guard, who goes down with it for a few seconds. Somebody who sleeps survives a fall of one storey, not of two.
- Girders under ceilings and the beams of the glass front. Glitch onto one and you stand on it, not behind it.
- Four heavy loads on cables. Cut the cable with the blade or a spike, or take the power from the magnet, and it lands on whoever is below. Impulse makes them swing, and you can ride them.
- The crane on the roof of Lethe House, and the gondola that hangs from it.

**People**

- Reading a guard from afar. On patrol the weapon hangs low and swings with the steps. Suspicious, it comes up and the head leads. On the search they go bent, and in a fight the stock is at the cheek.
- Listening to guards in a fight. From two on they share the work and say so a moment before: one keeps the place under aim where he saw you last, one comes round by another way, one goes to the door you would leave by. Leave that place unseen and they surround nothing. When one falls the others sort themselves anew, and the last one backs off and calls for help.
- The card between the candles in front of the tower. With it you are a customer, as long as you walk and stay out of staff areas.
- Standing in a crowd while nobody is looking for you.
- Hijacking a camera. One that Ghostwire can reach from where you stand has a faint cyan halo around its lens, the one it would take right now a brighter one. Until the hijack runs out it shows you everybody it sees, through walls. A second Ghostwire opens its picture.
- Listening. Conversations mark things on the map. Sleeping people remember things.
- The Retriever in the lab. He follows where you walked. Water breaks the trail.
- The Protector at Voss's side. He jumps the way you do.

**Things that react**

- Locked doors. From inside every one of them opens with its emergency release, a red handle under a green sign. The cells of the laboratory stay open once the terminal has released them.
- Breakers and the generator. Without power there is no light, no cameras and no lifts, and sealed doors let go. Someone will come to repair it.
- Fire spreads and sets off sprinklers. A fire alarm opens the staff doors, empties the offices and sends Voss to the panic room.
- Glass, of three kinds. The panes of the tower turn white and come down as a curtain of crumbs. Shops and old houses have thin ones that break into long blades. In the pump works and the station a mesh of wire holds the pieces together. You can go through all of them, and so can whoever you throw. What falls lies where it lands.
- Extinguishers. A white cloud hides you.
- Steam valves, car alarms, bottles, cans and vending machines. The third kick is free.
- The ARC, last tool of the launcher. It has a battery instead of rounds. People faint after a moment and die if you go on. Cameras, drones, breakers and the locks of staff doors burn out. Glass stops it.
- SHOCK rounds or the ARC and water, also under a sprinkler. A bottle held into a flame.
- Lamps. The LIGHT bar shows how visible you are, thunder hides loud noises. The red lamps on helmets are plain close by and nearly gone from fifteen metres on: from afar a guard is a shape in the dark.
- Guards who search. They comb the rafters with their flashlights, take turns when there are two of them, wake a sleeping colleague while the other keeps watch, notice when somebody no longer answers, and wonder about broken panes, grilles and lamps.
- Mercy, which is the harder way. Whoever is put to sleep wakes up after two and a half minutes and rings the alarm, unless you carry him eight metres from where he fell and lay him down: then he is bound until a colleague finds him. As long as nobody has died, the third, the sixth and the tenth guard asleep are paid for, and from the sixth on your hold closes faster.
- Hints. The first staff door, camera, armed guard ahead, guard seen from behind, wall too high to climb and body in the open each bring one quiet line, once, and never while anybody is alarmed. HINTS in the options switches them off.
- The sheet of music on the piano, and THE LAST PIANO on 93.4.
- Glitch itself. Jump many times in a row and it begins to notice you. Rest calms it.
- Blood. Killing leaves marks on walls and floors, putting people to sleep does not. Rain washes it off. BLOOD in the options hides it.

**Places**

- The quarter around the start. In the west the pump works of Meridian: a canteen, a hall with running pumps, and Valve Lane under its pipes. In the east Market Row: a noodle kitchen, a pawnbroker, a covered arcade and a capsule hotel. Every house can be walked through, and galleries one floor up join them all, with a footbridge across the street.
- Lethe House, where you once lived.
- The rooms behind the north corridor on every floor.
- Notes. They give away routines, routes and one room that is not on the plans.

Blueprints and crystals pay for 29 upgrades. Wren on the radio can be switched off in the options.

After the mission a page tells how you did it: six marks for craft, six for what you found, and your best results. A mission with a test function in it does not count.

Saves, options and those `records` are in `~/.config/null`.

## How it is built

Rust without any crates. SDL2 opens the window and OpenGL draws. Every file starts with a comment that says what it is for. Good places to start reading:

| File | Contents |
| --- | --- |
| `src/main.rs` | All state of a mission, in one struct |
| `src/game.rs` | One step of the simulation, 120 per second |
| `src/level.rs`, `src/homes.rs` | The tower and Lethe House as boxes, lamps and people |
| `src/westside.rs`, `src/eastside.rs`, `src/midway.rs` | The quarter around the start: pump works, Market Row, underpass and footbridge |
| `src/westfront.rs`, `src/eastfront.rs`, `src/midfront.rs` | The same places in detail |
| `src/backrooms.rs`, `src/clutter.rs` | Furniture, and what lies around |
| `src/ai.rs`, `src/vigil.rs`, `src/nav.rs`, `src/crowd.rs` | What characters notice, decide and how they walk |
| `src/teamwork.rs` | How guards share out a fight and a search, and what they call to each other |
| `src/hunter.rs`, `src/protector.rs` | The two special opponents |
| `src/abilities.rs`, `src/glitch.rs`, `src/combat.rs` | Powers and fights |
| `src/pounce.rs`, `src/plunge.rs`, `src/finisher.rs` | Drop assassinations: from an edge, out of a fall, and the scene that follows |
| `src/clinch.rs`, `src/raised.rs` | The hands during all of that |
| `src/assassin.rs`, `src/score.txt`, `src/knifework.rs`, `src/arteries.rs` | Assassinations from behind: the rules, every movement as notes, the hands, the blood |
| `src/heave.rs`, `src/ragdoll.rs`, `src/droop.rs` | Throwing bodies, and how a limp body moves |
| `src/arc.rs`, `src/arclight.rs`, `src/cramp.rs` | The ARC: its rules, its light, and how people shake |
| `src/veil.rs`, `src/hologram.rs`, `src/hologram.frag` | Blackout: the player as a hologram |
| `src/stains.rs`, `src/splatter.rs` | Blood: where it lands, how it looks |
| `src/rift.rs`, `src/nightmare.rs`, `src/visitors.glsl` | What Glitch looks like on the way, and who looks back at you |
| `src/marker.rs`, `src/callout.rs`, `src/mist.rs`, `src/cipher.rs`, `src/fault.rs` | The place you aim for, and the mist of pixels that rises there |
| `src/gravity.rs`, `src/gravity.glsl` | Impulse as a ball of bent space |
| `src/scan.rs`, `src/sights.rs`, `src/feed.rs` | What hijacked cameras show you |
| `src/pipes.rs`, `src/lines.rs`, `src/airways.rs` | Climbing, steel ropes and the ventilation |
| `src/holds.rs`, `src/grasp.rs` | Which rung or edge each hand is on, and how the arm gets there |
| `src/cuts.rs`, `src/headwork.rs`, `src/streak.rs`, `src/reel.rs` | The six cuts of the blade and the thrust, how they throw the view, the smear behind them, and how a blow throws somebody |
| `src/tread.rs`, `src/gaits.rs` | How everybody walks: a manner for each person, and feet that stay where they land |
| `src/footwork.rs` | How calm people set off, stop and turn round: what recorded people did with their feet |
| `src/drill.rs`, `src/bearing.rs` | How guards carry themselves and their weapons, on patrol and in a fight |
| `src/world.rs`, `src/latch.rs` | Power grid, doors and devices, and why nobody can be locked in |
| `src/grapple.rs`, `src/stray.rs`, `src/claw.rs`, `src/tether.rs`, `src/towed.rs` | The grapple: its rules, what becomes of a miss, its claw, its line, and what comes along on it |
| `src/optic.rs`, `src/oculus.rs`, `src/closer.rs` | The lens in the mask, and what it asks of everything far away |
| `src/piano.rs`, `src/rooms/grand.rs`, `src/audio/piano.rs` | The grand piano: who plays, how it looks, how it sounds |
| `src/radio.rs`, `src/audio/stations.rs` | The radios, and what their stations play |
| `src/moth.rs`, `src/cabinet.rs` | The arcade machine: the game, and who stands in front of it |
| `src/debrief.rs` | The page after the mission |
| `src/blaze.rs`, `src/sprinkle.rs`, `src/steam.rs` | Fire, water and steam |
| `src/loads.rs`, `src/toss.rs`, `src/vending.rs`, `src/motor.rs` | Hanging loads, bottles, vending machines, cars |
| `src/chatter.rs`, `assets/script.txt` | Conversations, Wren and memories |
| `src/fittings.rs`, `src/outfit.rs`, `src/rigging.rs` | Turn boxes into desks, racks, stairs and cranes |
| `src/rooms/` | Every storey of the tower and below it: `plan_*.rs` says what stands where, `look_*.rs` what it looks like |
| `src/glazing.rs`, `src/panes.rs`, `src/shards.rs`, `src/splinters.rs` | Glass: which kind stands where, how it looks, how it breaks, and what lies on the floor afterwards |
| `src/pounce.rs`, `src/finisher.rs`, `src/tackle.rs` | Dropping onto somebody, and what that looks like with the blade and with bare hands |
| `src/gore.rs`, `src/arteries.rs` | A drop kill through the player's own eyes, and where blood flies |
| `src/skins.rs`, `src/surfaces.glsl`, `src/traces.rs` | Photographed floors and walls, the dirt on them, and where feet and hands have worn them |
| `src/squad.rs`, `src/machines.rs`, `src/habit.rs` | Guards and machines as models, and what people do while they do nothing |
| `src/skyline.rs`, `src/traffic.rs`, `src/cityglow.rs` | The city around the platform, what flies and drives in it, and its light |
| `src/murk.rs`, `src/downpour.rs` | Haze around every lamp, and falling rain |
| `src/loading.rs` | From the start of the program to its first picture |
| `src/bake.rs` | Shadows and bounced light, computed at start-up |
| `src/shades.rs`, `src/shades.glsl`, `src/contact.rs` | Shadows of people and moving things in lamp light, and under their feet |
| `src/ownshade.rs`, `src/ownshade.glsl` | Shadows that people and the player's arms throw on themselves |
| `src/flashshade.rs` | Shadows in the light of shots, the ARC, explosions and fires |
| `src/echo.rs`, `src/echo.glsl` | Reflections on floors and polished walls |
| `src/hall.rs`, `src/post.rs` | Drawing the tower, glow and smooth edges |
| `src/hidden.rs`, `src/meter.rs` | Leaves out walls nobody sees, and a stopwatch for the parts of a picture |
| `src/steady.rs`, `src/steady.frag` | Averages each picture with the ones before it, so that cables, fences and railings stay calm while you move, and fills in what was not drawn |
| `src/pace.rs`, `src/kept.rs` | Chooses how many pixels are drawn, and keeps the light of the city for the next start |
| `src/actor.rs`, `src/motion.rs` | Animated people |
| `src/hero.rs`, `src/poise.rs`, `src/ownbody.rs`, `src/arsenal.rs` | The player's body, coat, arms and weapons |
| `src/arms.rs`, `src/arm_left.rs`, `src/arm_right.rs`, `src/arm_climb.rs` | The arms in front of the camera, five fingers each. One file per job |
| `src/lefthand.rs`, `src/righthand.rs`, `src/shove.rs`, `src/heft.rs` | What each hand is busy with, and the gestures of Impulse and of a throw |
| `src/trigger.rs` | FIRE, from the press of the key to the moment the fist closes and the round leaves |
| `src/launcher.rs`, `src/sleeve.rs` | The wrist launcher with its moving parts and lights, and the arm it is bent to |
| `src/headlock.rs`, `src/duet.rs` | The hold around a throat, and films of both hands together |
| `src/audio.rs`, `src/listen.rs` | Mixer, reverb, music, and what is audible where |
| `src/rehearsal.rs`, `src/tour.rs`, `src/portrait.rs` | The game played by a script, and prepared views of places and of the player |
| `src/missions.rs`, `src/stress.rs` | Tests that play whole missions, and one that plays for hours without a plan |

### Look things up, try things out

The scripts in `dev/` run from anywhere and find the compiler themselves. Each explains itself in its first lines.

| Command | What it does |
| --- | --- |
| `dev/peek rope`, `dev/peek -w rope`, `dev/peek -i pipes` | Shows one function, finds places, explains a file. [docs/agents/MAP.md](docs/agents/MAP.md) lists all files |
| `dev/check`, `dev/build` | Finds mistakes in 10 seconds, builds in 30 |
| `dev/test` | 998 tests, among them whole missions with real key presses. 44 more are switched off: hours of random play, demos and measurements. Without `assets/packed` 77 are skipped |
| `dev/start` | Opens the game as a player does, without a window: loading, title, new game, save, load |
| `dev/play "alone, guard 2, X, wait 1"` | Plays the game by script and tells what happens. `film .05 12` in the script takes pictures |
| `dev/shot spawn`, `dev/shot at=0,1.6,19,0,2,-30` | Photographs a prepared view or any place |
| `dev/film hands-cut-a 0.0167 16` | Films a movement, all pictures on one page |
| `dev/plan 5`, `dev/plan -n 5` | Floor plan of a storey, and where guards can walk |
| `dev/compare OLD_PROGRAM spawn lobby` | Shows what a change did to the picture |
| `dev/bench`, `dev/slow bench` | Frame rates, on either graphics card. See [PERFORMANCE.md](PERFORMANCE.md) |
| `dev/lane NAME`, `dev/publish MESSAGE_FILE` | A second working folder, and one commit on GitHub after all checks |
| `dev/bundle NAME` | Packs the models and textures for a release |

### Working on it with an AI agent

[AGENTS.md](AGENTS.md) is what an agent should read first. It is short on purpose: how to look something up without reading whole files, how to try a change without a person at the keyboard, and the rules of the project. Recipes for each kind of work are in `.claude/skills`. `dev/test` keeps the map up to date and says when a guide mentions something that no longer exists.

## Known limits

- One mission. Collision uses upright boxes, so crates do not tumble.
- The street is held up by the processor, at about five milliseconds a picture on a fast one. Fewer pixels help little there.
- During a low cut to the left the left hand nearly leaves the picture, to make room.
- A cut hits when the key is pressed, three pictures before the blade is seen to arrive. The body and the blood wait for the blade, the message on the display does not.
- A foot still slides by one or two centimetres now and then, mostly when somebody stops.
- The sign for a falling claw is wrong now and then: once in a hundred misses in a test.
- On a roof nobody can reach, a loud radio plays on. After six tries the guards have got used to it.
- The coat passes through walls and furniture. In third person the gloves are the old ones.
- The ARC does not show in mirrors. A veiled player does.
- Looking straight down with a wide field of view shows two pale strips of the hood.
- LOW has a simpler Glitch, no bent space around Impulse, and its thin lines still flicker while you move.
- A thrown body lands where the ring is and then slides on a little.
- Up to eight moving bodies cast shadows on one piece of scenery. People shade themselves only within thirteen metres and from the one lamp that lights them most. Turrets and doors cast shadows only in a flash.
- Floors show an approximate reflection. Only the wet street and the nearest mirror have a real one.
- Only one explosion or muzzle flash at a time lights up a room. Its shadows leave out most small things, and with LOW or LIGHTNING / SOFT there are none.
- Voices are synthetic. They were checked by speech recognition, not by ear.

## Credits

Materials, models, recordings, voices and people come from free libraries. See the [credits and licences](assets/licenses/README.md) and the [asset pipeline](assets/README.md). See the [roadmap](ROADMAP.md) for what is next.

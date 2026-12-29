# Map of the source

Made by `dev/peek -m` from the first comment of every file. Do not edit it, change the comment.
Numbers are lines. `dev/peek src/FILE.rs` shows what is inside, `dev/peek NAME` one function.

## Start here

- `main.rs` 760: NULL
- `game.rs` 842: One simulation step, and everything the player's own body does
- `store.rs` 272: Every simulation type declares its layout once through data!
- `math.rs` 226: Vectors, axis-aligned solids and ray queries shared by every system
- `settings.rs` 348: Player options and the files kept between sessions
- `keys.rs` 539: Which key does what
- `tests.rs` 939: Rules of the game, checked without a window

## What the player can do

- `abilities.rs` 464: The five cybernetic powers and every upgrade
- `glitch.rs` 556: Glitch: finding out where a teleport ends up, and doing it
- `combat.rs` 733: Blade, launcher, enemy fire and everything that hurts
- `cuts.rs` 441: The cuts with the blade: which one comes next, what it met, and how the eyes go along
- `rounds.rs` 326: The launcher's unusual rounds
- `arc.rs` 981: ARC: a tool of the wrist launcher
- `plunge.rs` 1002: Falling with the blade raised
- `pounce.rs` 431: Attacks from above, and from below
- `finisher.rs` 619: What a drop assassination looks like: a short scene played on top of the rules
- `heave.rs` 1247: Throwing somebody who hangs over the player's shoulder
- `ragdoll.rs` 523: A person without any strength left: sixteen joints that fall, swing and drag along after each other
- `droop.rs` 144: From the joints of a limp body (ragdoll.rs) to the bones of a drawn person
- `cramp.rs` 151: What a current does to a body (arc.rs): every muscle pulls at once
- `reel.rs` 64: What a blow does to the body that takes it: the chest is thrown the way the blade goes, the head follows a moment later, and both swing back
- `toss.rs` 590: Bottles and cans: things to pick up and throw
- `guest.rs` 289: Walking in through the front door
- `cheats.rs` 668: Test functions: switches that break the rules on purpose, to try things out
- `veil.rs` 176: VEIL, the power BLACKOUT: how much of the player is a hologram right now
- `shock.rs` 275: Shock waves: what Impulse, explosions and EMP rounds leave in the air for a moment

## Moving

- `physics.rs` 258: Fixed-step motion against axis-aligned solids
- `pipes.rs` 540: Climbing: pipes, cable bundles, rung ladders and chains
- `lines.rs` 136: Riding down a cable: two steel ropes that somebody strung up to move loads
- `holds.rs` 902: Hands and feet while climbing: which rung each of them is on, and where a ledge is gripped
- `airways.rs` 508: The big ventilation system of the tower: ways above and between the storeys
- `boom.rs` 195: Where the picture is taken from
- `headwork.rs` 334: What the player's head does by itself: it follows a swing of the blade, jerks back from a shot, bobs along on a ladder, looks at the hands in a hold
- `moves.rs` 324: Tests of crouching, sliding and the second jump in midair, played with the real keys of a new game: every press goes through keys.rs like in the wind…

## Characters

- `ai.rs` 1298: Characters: what they notice, what they conclude and what they do about it
- `nav.rs` 452: Navigation graph, generated from the solids so it always matches the level
- `crowd.rs` 266: Ordinary people: where they are, when they open an umbrella, and how to hide among them
- `seats.rs` 130: People on chairs
- `hunter.rs` 274: The Retriever: Voss Neural's answer to somebody who keeps getting away
- `protector.rs` 277: The Protector: a bodyguard with a copy of what the player carries
- `vermin.rs` 281: Rats
- `chatter.rs` 591: People talking: conversations to overhear, Wren on the radio, and what sleeping people remember
- `scan.rs` 332: What hijacked cameras see for the player
- `torch.rs` 203: Flashlights: guards carry one on the shoulder and switch it on when it is too dark to see, or when something made them curious

## The place

- `level.rs` 1963: The Spire, described once as data
- `district.rs` 216: Two showpieces of the approach, built from single plates: the round vault door and the cargo crates
- `homes.rs` 786: Lethe House: the block of flats across the bridge from the night market
- `westside.rs` 897: The buildings between the approach and the west alley: x -21 to -5.5, z -18 to 18
- `westfront.rs` 1696: The west side of the approach in detail
- `eastside.rs` 954: Market Row: the houses between the approach and the night market, x 5.5 to 21, z -18 to 18
- `eastfront.rs` 1747: Market Row in detail: shop fronts, windows, doors, awnings, signs, washing, and the furniture that belongs to its shops
- `midway.rs` 458: The middle of the approach: what joins the works in the west and Market Row in the east
- `midfront.rs` 254: The middle of the approach in detail: the foot of the terrace with the underpass, the footbridge and the switch house
- `backrooms.rs` 342: The rooms behind the north corridor, and the panic room: large furniture that gives each of them a purpose
- `clutter.rs` 978: What people leave lying around: bins, boxes, tools, coffee, paperwork
- `outskirts.rs` 249: What lies around the platform: the neighbouring towers, and everything that ties the platform to them
- `mission.rs` 415: Mission 01, "A Debt of Memory": objectives, documents and the ending

## Things that react

- `world.rs` 866: The machinery of the district: power, doors, lifts, cameras, glass, fuel, fire and water, plus everything the player can do with the USE key
- `blaze.rs` 720: Fire that spreads, and what puts it out
- `sprinkle.rs` 349: Sprinklers, wet floors and the fire alarm
- `steam.rs` 290: Steam: from grates in the street, and from the valves of old pipes
- `hearth.rs` 191: Fires in old oil drums, and the people who live around them
- `loads.rs` 666: Heavy things on long cables: cargo below a crane arm, scrap on an electromagnet, a chandelier, and a cage of memories in the middle of the atrium
- `vending.rs` 209: Vending machines: SLAKE and MNEMO, the two drinks everybody in the city can afford
- `motor.rs` 276: Parked cars, and their alarms
- `storm.rs` 149: The thunderstorm over the city
- `incidents.rs` 201: Chains of events, checked without a window: a power cut and everything it causes, people noticing that something is wrong, and the long way to end th…
- `stains.rs` 346: Blood, and where it ends up
- `glimmer.rs` 316: Which things Ghostwire could take from here, and how strongly they show it

## Turning boxes into architecture

- `geometry.rs` 728: Batch collects corners, four per face, Mesh is a batch on the graphics card, and Stream one that changes in every picture
- `mesh.rs` 953: Shapes for the older, simple people and their gear, and tools the newer code still uses: tube, oval, milled for a block with bevelled edges, cross an…
- `surface.rs` 247: Pictures on surfaces: loads the procedural and the photographed textures into their units, and draws the mirror picture of the street for wet asphalt
- `fittings.rs` 1393: Turns the plain boxes of the level into architecture and furniture
- `outfit.rs` 887: What the furniture of backrooms.rs looks like
- `stacks.rs` 702: The buildings between the street and the headquarters: cooling stacks, hanging decks, the terrace, and the sealed gates at the edge of the platform
- `tenement.rs` 560: Lethe House and the crane, in detail
- `rigging.rs` 622: What the loads of loads.rs look like: the rope or chain, what hangs on it, and the pieces that are left when it has come down
- `wiring.rs` 298: What runs along bare walls: conduits, water pipes, loose cable, and the boxes they end in
- `scraps.rs` 157: What nobody sweeps up: paper, flattened boxes, crushed cans, bits of cable, crumbs of concrete
- `rungs.rs` 308: What the climbable things of pipes.rs look like
- `sheetmetal.rs` 217: What the airways look like (airways.rs says where they are)
- `props.rs` 65: Barrels and generators: photographed models that stand in the street until they explode
- `pickups.rs` 496: Models for the things to pick up
- `litter.rs` 314: Draws what clutter.rs has put into the level: about fifty kinds of furniture, tools and rubbish, from photographed models (tools/pack_clutter.py)
- `neon.rs` 220: Neon signs: bent glass tubes, their glow on the wall behind, and lit letters
- `assets.rs` 327: Offline asset formats produced by tools/pack_assets.py

## Drawing a picture

- `render.rs` 2272: The window, what the keys and the mouse do, and the order in which a picture is drawn
- `light.rs` 340: Full-quality scene targets
- `hall.rs` 1090: Draws the headquarters, the streets around it and the undercity
- `city.rs` 808: Draws the city around the platform: towers, bridges, billboards, traffic
- `post.rs` 234: The last steps before a picture reaches the screen: eyes that get used to the dark, a glow around bright things, colours for the display (lens.frag),…
- `steady.rs` 239: Calm edges: thin cables, fences and railings no longer crawl when the camera moves
- `lamps.rs` 454: Chooses which lamps shine on what
- `bake.rs` 805: Works out, once at start-up, where the light of every lamp ends up
- `shades.rs` 324: Shadows of people, crates, drones and hanging loads in the light of lamps
- `contact.rs` 221: Contact shadows: the small dark places where something touches the floor
- `beams.rs` 262: Draws the flashlights of torch.rs
- `echo.rs` 106: Reflections on floors, puddles and polished walls indoors
- `looking_glass.rs` 308: Mirrors that really show the room, and the player in it
- `hidden.rs` 337: Saves the graphics card from painting walls nobody can see
- `meter.rs` 127: A stopwatch for the parts of a picture, only used while measuring (--benchmark with --profile-passes, or --tour with --meter)
- `hud.rs` 1154: Everything drawn flat on top of the 3D picture: status bars, markers, prompts, documents and menus
- `letters.rs` 145: Text on the flat overlay, in a real typeface at any size
- `testing.rs` 203: The page TESTING of the pause menu, and the small label that tells what is on

## Effects

- `arclight.rs` 873: Draws the arc of arc.rs: a channel of light from the launcher to its target
- `blasts.rs` 312: Draws the shock waves of shock.rs: the front of an Impulse, the fire and smoke of an explosion, and the dust both of them push along the ground
- `flames.rs` 295: Draws what blaze.rs and sprinkle.rs work out: flames, smoke, extinguisher powder, water from the ceiling, the nozzles it comes from, and the marks al…
- `plumes.rs` 364: Draws the steam of steam.rs, the iron it comes out of, and the fires of hearth.rs
- `breeze.rs` 82: Wind for small things that hang: washing on its lines, paper lanterns, the cloths in the doors of Market Row
- `splatter.rs` 158: Draws the blood of stains.rs: patches on floors and walls, and the drops on their way there
- `streak.rs` 78: The smear behind a fast blade
- `gravity.rs` 158: Impulse, as the whole screen sees it: a ball of bent space gathers in front of the palm, tears loose, flies along the aim and bends the light of ever…
- `rift.rs` 443: The clock of a Glitch
- `nightmare.rs` 626: Glitch, as the whole screen sees it: the picture falls apart into data and is put together again at the other end
- `marker.rs` 482: The Glitch marker: the player's own afterimage, arriving before the player does
- `afterimage.rs` 118: The player's own afterimage, standing where a Glitch would end before the player gets there
- `sights.rs` 282: Draws what hijacked cameras (scan.rs) and trackers show through walls: people as a scan with their bones inside, machines as a wire frame, a mark tow…
- `feed.rs` 249: Words and numbers about cameras: the small count beside the status bars while hijacked cameras watch for the player, distances of people behind walls…
- `glow.rs` 133: The faint light on things that Ghostwire could take from here
- `hologram.rs` 288: Draws the player as a hologram while BLACKOUT is active

## People on screen

- `actor.rs` 1927: Draws animated people
- `motion.rs` 348: What a character is doing, as plain data the simulation owns
- `gait.rs` 181: Visual pose derived from resolved fixed-step movement
- `skin.rs` 291: The patrol uniform uses the lower part of the imported walking rig
- `armor.rs` 849: Hard armour and weapons for security characters
- `hero.rs` 1336: NULL, the player: one skinned body for the third person and the shadow, and a pair of arms for the first person
- `poise.rs` 418: What the player's own body is doing, beyond the legs
- `ownbody.rs` 301: The player's own body, as seen when looking down in first person

## The player's arms

- `arms.rs` 313: The player's arms in front of the camera: a skeleton of their own with five real fingers per hand
- `arm_left.rs` 455: The left arm in front of the camera: at rest, the launcher, and the powers
- `arm_right.rs` 162: The right arm in front of the camera: the blade, bottles and cans
- `arm_climb.rs` 52: Both arms in front of the camera while climbing: ladders, pipes, chains, ropes, ledges
- `lefthand.rs` 180: What the left hand is up to, and since when
- `righthand.rs` 172: What the right hand has in it, as the player sees it
- `shove.rs` 139: The gesture of Impulse, made of code instead of a recorded clip
- `heft.rs` 219: How the player heaves a body off the shoulder: both arms, made of code instead of a recorded clip, like Impulse in shove.rs
- `grasp.rs` 160: Bends the player's arms and legs until hands and feet are on what is being climbed
- `clinch.rs` 398: Hands on a victim: the player's arms during a drop assassination
- `raised.rs` 109: The blade raised in a fall, and the cut across the ground at the end of it
- `headlock.rs` 86: The sleeper hold on somebody who stands: one arm around the throat, the other hand pressing the head into it
- `launcher.rs` 1289: VECTOR, the launcher on the inside of the player's left wrist: its shape, its moving parts and its lights
- `sleeve.rs` 158: The outline of the player's left forearm, read from the mesh that is really drawn
- `arsenal.rs` 225: The player's two weapons, in real sizes

## Sound

- `audio.rs` 338: Everything the player hears
- `listen.rs` 324: Describes the player's surroundings to the sound system, once per frame
- `audio/bank.rs` 144: The recordings, built into the executable
- `audio/cues.rs` 265: What each game event sounds like
- `audio/voice.rs` 195: One playing recording, and how it is placed around the listener
- `audio/mixer.rs` 306: Brings every source together and shapes the final output
- `audio/dsp.rs` 181: Small signal-processing parts shared by the rest of the audio code
- `audio/reverb.rs` 105: Echoes of the space the player is standing in
- `audio/beds.rs` 465: Continuous sound of the surroundings: weather, city, building and machines
- `audio/far.rs` 309: The rest of the city: what happens many streets away
- `audio/arcing.rs` 145: The ARC while it burns: from the launcher on the wrist, and from whoever it holds
- `audio/rush.rs` 71: Wind in the ears of somebody who falls, or rides down a rope
- `audio/score.rs` 687: The soundtrack: six layers that fade in and out with the danger
- `audio/speaker.rs` 122: Keeps the sound card fed from a thread of its own
- `audio/tests.rs` 827: Checks on the finished output

## Pictures and scripts for checks

- `tour.rs` 1509: --tour: photographs the whole mission for visual checks
- `portrait.rs` 1823: Portraits of the player, for visual checks
- `arcshots.rs` 170: Portrait shots of the electric arc (arc.rs, arclight.rs)
- `duet.rs` 139: Both hands at once: films of what happens when one hand is still busy and the other one begins
- `together.rs` 300: Tests for both hands at once
- `rehearsal.rs` 562: --play: the game played by a script, to find out what happens without a hand on the mouse and without compiling anything
- `missions.rs` 191: The whole mission from the first step to the landing pad, with real keys: three ways into the tower, both endings, and everybody at their posts
- `stress.rs` 709: Somebody without a plan plays for hours: random keys from everywhere, with everything the player can own, and saves in between
- `stage.rs` 423: --cast: photographs the characters for visual checks
- `title.rs` 157: The scenes behind the title screen: NULL somewhere in the district, filmed by a slowly moving camera, with the real mission going on around them
- `briefing.rs` 80: A small card with the most important keys

## Shaders (GLSL 1.20)

- `actor.frag` 344: Two materials in one program so that an armoured guard is a single draw call: textured skin, hair and clothes from the avatar's atlas (col.a = 0) arm…
- `actor.vert` 95: Skinned characters
- `afterimage.frag` 40: One colour of the afterimage: edges glow, the inside stays clear, so that nobody can hide behind it
- `afterimage.vert` 40: The player's body at the target of a Glitch, before the player is there
- `aftershock.glsl` 95: What stays behind after a Glitch: for a blink something in the world is wrong, away from where the player aims
- `air.frag` 97: What lies between the camera and the walls: gloom in corners, and haze in the beams of flashlights
- `arc.frag` 40: One stroke of the arc: white-hot in the middle, violet where it cools down
- `arc.vert` 11: Strokes of light, see arclight.rs
- `beams.vert` 10: Shadow maps of the flashlights: draws the world as one lamp sees it
- `city.frag` 172: The towers around the platform, the bridges to them, billboards and traffic
- `city.vert` 21: The city around the platform (city.rs)
- `contact.frag` 16: The dark seam where something touches the floor: a bar with a soft rim
- `echo.frag` 18: Keeps the picture for the reflections of the next frame (echo.rs): half as large, colour in rgb and the distance along the line of sight in alpha
- `echo.glsl` 55: Reflections found in the picture of the last frame, see echo.rs
- `feed.glsl` 33: The picture of a hijacked camera, as the player sees it while looking through it: a cheap wide lens, scan lines, noise and a colder colour
- `gravity.glsl` 156: How Impulse bends space, and how other shock waves shake the picture
- `grow.frag` 15: Double a picture with a soft 3x3 brush
- `hall.frag` 663: Interiors, streets and machines
- `hall.vert` 43: Everything drawn by hall.rs
- `haze.glsl` 15: Night air between the towers, in linear light
- `heaven.frag` 52: Night sky over the city: low clouds, lit from below by the streets
- `hologram.frag` 129: The player as a hologram (BLACKOUT), second half: lays the sheet that hologram.rs had drawn (see veil.glsl for what is on it) over the picture
- `lens.frag` 100: From the finished scene to what the eye sees: exposure, glow, haze, a dirty visor, the pictures of Glitch, Impulse and cameras (inserted below), and…
- `lighting.glsl` 322: The strongest lamps near whatever is being drawn, chosen by lamps.rs
- `litter.frag` 83: Bins, boxes, tools and paperwork, drawn by litter.rs
- `litter.vert` 19: Furniture and litter: turned around the vertical axis, then put in its place
- `looking_glass.frag` 44: An old mirror: the picture drawn from behind the glass (looking_glass.rs), a little dark and green, with the silver coming off along the edges
- `marker.frag` 53: Everything of the Glitch marker apart from the body: plain glowing pieces, and the broken light on the floor
- `marker.glsl` 26: Shared by the two marker programs (afterimage.vert/.frag and marker.frag): random numbers, stepped time and the three colours
- `measure.frag` 21: How bright is this picture?
- `metal.frag` 213: Weapons, gear and the simple people: worn steel, leather, the lights of the launcher, rain and blood on the blade
- `neon.frag` 65: Neon signs (neon.rs): the light of glass tubes, added to what is behind them
- `neon.vert` 13: Neon signs (neon.rs)
- `nightmare.glsl` 696: What Glitch does to the whole picture while the player is between two places
- `nooks.frag` 58: Where little light gets in: corners, the gap below a cupboard, folds
- `prop.frag` 32: Barrels and generators (props.rs)
- `reflection.frag` 13: The street as its own mirror sees it: only rough colours, nobody looks closely
- `scan.glsl` 21: People seen through a wall by a hijacked camera or a tracker (scan.rs, sights.rs)
- `shades.glsl` 121: Shadows of everything that moves: people, crates, drones, hanging loads
- `shadow.glsl` 7: Parallel projection along the key light
- `shrink.frag` 31: Halve a picture for the glow
- `smooth.frag` 105: The last step: from the finished picture to the window
- `soothe.frag` 19: Calm the picture of nooks.frag: average four neighbours along one direction, but only those at about the same distance, so that no gloom leaks around…
- `stains.frag` 107: Blood on floors and walls, drawn by splatter.rs
- `stains.vert` 11: One patch of blood: a rectangle on a surface, cut off where the surface ends
- `steady.frag` 110: Averages this picture with the ones before it
- `storm.glsl` 13: Lightning, as set by storm.rs
- `streak.frag` 23: The light a fast blade drags behind it: thin lines of what the steel reflects, brightest right behind the edge and near the point
- `torch.glsl` 19: Flashlights of the guards (torch.rs, beams.rs)
- `veil.glsl` 64: The player as a hologram (BLACKOUT), first half
- `visitors.glsl` 773: Who looks back in the third beat of a Glitch
- `wet.frag` 151: The street and the ground outside: asphalt, puddles with a real mirror picture, lane markings, rings of raindrops
- `world.vert` 24: Some floors of hall.vert lie in the same plane as the streets

## Scripts

- `tools/actor_poses.py` 488: The clip library: one animation for each thing a character can do
- `tools/actor_rig.py` 338: Skeleton math and FBX sampling, shared by the avatar packer and pose library
- `tools/arm_climb.py` 58: How the fingers hold on to things while climbing: ladders, pipes, chains, ropes, ledges
- `tools/arm_left.py` 320: The left arm in front of the camera: at rest, the launcher, and the powers
- `tools/arm_right.py` 401: The right arm in front of the camera: the blade, bottles and cans
- `tools/arm_shape.py` 206: Better sleeves and gloves for the arms in front of the camera
- `tools/check_geometry.py` 51: Compare deterministic GPU buffer and display-list renders without a display
- `tools/cut_view.py` 178: Draw a clip of the right arm as a film strip, without starting the game
- `tools/draw_posters.py` 200: Draw the posters, notices and graffiti of the city into source/posters/textures
- `tools/draw_signs.py` 315: Bend the neon signs of the city, and put them all into one picture
- `tools/fetch_actors.py` 69: Download and verify the Rocketbox sources that pack_actors.py needs
- `tools/fetch_assets.py` 202: Fetch the pinned licensed source set
- `tools/hand_rig.py` 444: Hands with five real fingers, for the arms in front of the camera
- `tools/hand_view.py` 131: Draw hands from all sides, without starting the game
- `tools/pack_actors.py` 335: Convert the pinned Rocketbox avatars into the files src/actor.rs loads
- `tools/pack_assets.py` 128: Convert the verified Poly Haven sources into NULL's offline runtime formats
- `tools/pack_clutter.py` 392: Pack furniture and litter from Poly Haven into one file, packed/clutter.ncl
- `tools/pack_facades.py` 64: Pack the ambientCG tower fronts into block-compressed textures for the city
- `tools/pack_font.py` 69: Turn the typeface of the user interface into one picture the game can scale freely
- `tools/pack_player.py` 906: Build the player's body, NULL, from two Rocketbox avatars and our own armour
- `tools/pack_rig.py` 118: Pack the pinned Cesium Man GLB skeleton, weights and sampled walk matrices
- `tools/pack_sounds.py` 1333: Bake every sound the game embeds into one file, assets/sfx/bank.bin
- `tools/pack_speech.py` 146: Speak every line of assets/script.txt offline, and pack the result for the game
- `tools/pack_voices.py` 105: Generate the spoken lines offline with Piper, a local text-to-speech program
- `tools/player_poses.py` 549: Every animation of the player's body, NULL
- `tools/player_shapes.py` 474: Shapes that dress the player: fitted plates, inlaid light seams, belts and a coat
- `tools/shape_home.py` 638: Make what no free model covers: rugs, curtains, a made bed, framed paintings
- `tools/tour.py` 46: Photograph the mission and build contact sheets

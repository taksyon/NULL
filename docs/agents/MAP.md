# Map of the source

Made by `dev/peek -m` from the first comment of every file. Do not edit it, change the comment.
Numbers are lines. `dev/peek src/FILE.rs` shows what is inside, `dev/peek NAME` one function.

## Start here

- `main.rs` 906: NULL
- `game.rs` 1063: One simulation step, and everything the player's own body does
- `store.rs` 272: Every simulation type declares its layout once through data!
- `math.rs` 226: Vectors, axis-aligned solids and ray queries shared by every system
- `settings.rs` 418: Player options and the files kept between sessions
- `keys.rs` 561: Which key does what
- `tests.rs` 960: Rules of the game, checked without a window

## What the player can do

- `abilities.rs` 468: The five cybernetic powers and every upgrade
- `glitch.rs` 581: Glitch: finding out where a teleport ends up, and doing it
- `combat.rs` 828: Blade, launcher, enemy fire and everything that hurts
- `cuts.rs` 764: The cuts with the blade: which one comes next, what it met, and how the eyes go along
- `rounds.rs` 218: The launcher's unusual rounds
- `arc.rs` 992: ARC: a tool of the wrist launcher
- `plunge.rs` 1179: Falling with the blade raised
- `pounce.rs` 455: Attacks from above, and from below
- `finisher.rs` 845: What a drop assassination looks like: a short, violent scene played on top of the rules
- `assassin.rs` 1246: Assassinations from close behind: who can be taken, in which way, and the second that follows
- `score.rs` 282: The movements of an assassination, written down like notes: who is where at which moment
- `arteries.rs` 117: The blood of an assassination: where somebody is opened, which way it flies, and how much of it comes with every beat of the heart
- `heave.rs` 1269: Throwing somebody who hangs over the player's shoulder
- `ragdoll.rs` 537: A person without any strength left: sixteen joints that fall, swing and drag along after each other
- `droop.rs` 145: From the joints of a limp body (ragdoll.rs) to the bones of a drawn person
- `cramp.rs` 151: What a current does to a body (arc.rs): every muscle pulls at once
- `reel.rs` 64: What a blow does to the body that takes it: the chest is thrown the way the blade goes, the head follows a moment later, and both swing back
- `toss.rs` 591: Bottles and cans: things to pick up and throw
- `guest.rs` 289: Walking in through the front door
- `cheats.rs` 683: Test functions: switches that break the rules on purpose, to try things out
- `veil.rs` 176: VEIL, the power BLACKOUT: how much of the player is a hologram right now
- `shock.rs` 307: Shock waves: what Impulse, explosions and EMP rounds leave in the air for a moment

## Moving

- `physics.rs` 271: Fixed-step motion against axis-aligned solids
- `pipes.rs` 568: Climbing: pipes, cable bundles, rung ladders and chains
- `lines.rs` 136: Riding down a cable: two steel ropes that somebody strung up to move loads
- `holds.rs` 944: Hands and feet while climbing: which rung each of them is on, and where a ledge is gripped
- `footing.rs` 358: Feet on narrow things: girders under a ceiling, the top of a wall, a beam across a room
- `airways.rs` 508: The big ventilation system of the tower: ways above and between the storeys
- `boom.rs` 315: Where the picture is taken from
- `headwork.rs` 755: What the player's head does by itself: it follows a swing of the blade, jerks back from a shot, bobs along on a ladder, looks at the hands in a hold
- `moves.rs` 324: Tests of crouching, sliding and the second jump in midair, played with the real keys of a new game: every press goes through keys.rs like in the wind…

## Characters

- `ai.rs` 1480: Characters: what they notice, what they conclude and what they do about it
- `nav.rs` 660: Navigation graph, generated from the solids so it always matches the level
- `crowd.rs` 266: Ordinary people: where they are, when they open an umbrella, and how to hide among them
- `seats.rs` 224: People on chairs
- `hunter.rs` 274: The Retriever: Voss Neural's answer to somebody who keeps getting away
- `protector.rs` 277: The Protector: a bodyguard with a copy of what the player carries
- `vermin.rs` 281: Rats
- `chatter.rs` 600: People talking: conversations to overhear, Wren on the radio, and what sleeping people remember
- `scan.rs` 332: What hijacked cameras see for the player
- `torch.rs` 203: Flashlights: guards carry one on the shoulder and switch it on when it is too dark to see, or when something made them curious

## The city around it, the sky, the rain

- `skyline.rs` 1419: What the towers around the platform look like: fronts, balconies, corridors, pipes, machines, laundry and signs
- `rooftops.rs` 576: The low roofs next to the deck, and what machines and people have left up there
- `roofing.rs` 305: What covers the flat roofs around the street: sheets of felt with tar over their seams, patches where it leaked, strips where a wall begins, sheet me…
- `halos.rs` 135: The air between the towers, worked out once in small for each picture
- `ledwall.rs` 48: The pictures on the big screens of the city: the people of this game, photographed in the lobby and shown again as tall as a house
- `traffic.rs` 628: Life between the towers: cars on the motorways and above them, a train, drones, a few birds, warning lights that breathe, and steam
- `downpour.rs` 225: Falling rain, as a camera sees it
- `stencil.rs` 139: Painted letters: numbers on gates and tanks, names on doors, sprayed through cut-out sheets

## Laboratories and archive

- `rooms/gear.rs` 697: Furniture and machines of the laboratories and the archive: where each piece stands, and which parts of it are solid
- `rooms/parts.rs` 580: Small parts that laboratories and server rooms are full of: handles, taps, hoses, castors, bottles, racks of vials, straps and buckles
- `rooms/labware.rs` 1385: How the furniture of the laboratories is built: cupboards and sinks, the fume hood, the chair with its lamp and its wires, the scanner and its console
- `rooms/serverware.rs` 968: How the furniture of the archive is built: server cabinets with everything that hangs out of them, the drawers of the index, the cooling, the network…
- `rooms/custody.rs` 696: How the rooms are furnished in which people are asked, kept and forgotten: the consent room with its mirror, the cells, and what the fire left of Pro…
- `rooms/passages.rs` 613: What stands and hangs in the corridors of the laboratories and the archive: handrails and the seats of those who wait, laundry, notices, switches, an…
- `rooms/stores.rs` 543: What stands in the back rooms of the laboratories and the archive: vessels that keep things cold, medicine behind glass, screens for the last bit of…
- `rooms/tree.rs` 307: The Memory Tree: a column of glass pipes through the whole tower, and the platforms that grow out of it
- `rooms/airy.rs` 98: What chairs, stools and trolleys are to the light: a few small blocks instead of one closed box
- `rooms/overhead.rs` 329: What is above everybody's heads on the third floor: beams of concrete that carry the garden, the pipes and cables that were screwed to them later, an…
- `prints.rs` 308: Labels, screens, dials and the fronts of servers: everything flat that is too fine to be built
- `prints_map.rs` 125: Where each picture of tools/draw_prints.py lies on its page

## The place

- `level.rs` 1956: The Spire, described once as data
- `district.rs` 18: Flat circles for all kinds of marks
- `homes.rs` 786: Lethe House: the block of flats across the bridge from the night market
- `westside.rs` 903: The buildings between the approach and the west alley: x -21 to -5.5, z -18 to 18
- `westfront.rs` 1630: The west side of the approach in detail
- `eastside.rs` 1000: Market Row: the houses between the approach and the night market, x 5.5 to 21, z -18 to 18
- `eastfront.rs` 1754: Market Row in detail: shop fronts, windows, doors, awnings, signs, washing, and the furniture that belongs to its shops
- `midway.rs` 530: The middle of the approach: what joins the works in the west and Market Row in the east
- `midfront.rs` 354: The middle of the approach in detail: the foot of the terrace with the underpass, the footbridge and the switch house
- `backrooms.rs` 313: The rooms behind the north corridor, and the panic room: large furniture that gives each of them a purpose
- `clutter.rs` 1251: What people leave lying around: bins, boxes, tools, coffee, paperwork
- `leftovers.rs` 111: What people left behind in the lower half of the level: eleven corners that were bare
- `errands.rs` 86: Small errands: three people of the lower half get one more thing to do than stand, sit or pass by
- `outskirts.rs` 298: What lies around the platform: the neighbouring towers, and everything that ties the platform to them
- `mission.rs` 428: Mission 01, "A Debt of Memory": objectives, documents and the ending

## The rooms of the tower

- `rooms/plans.rs` 58: What stands where in the rooms of the tower and below it, one file per storey
- `rooms/looks.rs` 154: What the rooms of the tower and below it look like, one file per storey
- `rooms/plan_lobby.rs` 449: The ground floor: lobby, security office, cafe, stairs and the corridor behind them: what stands where
- `rooms/look_lobby.rs` 1237: The ground floor: lobby, security office, cafe, stairs and the corridor behind them: what it looks like
- `rooms/plan_offices.rs` 306: The first floor: open-plan office, records and the meeting room: what stands where
- `rooms/look_offices.rs` 407: The first floor: open-plan office, records and the meeting room: what it looks like
- `rooms/office_kit.rs` 566: Things that stand in more than one storey of an office tower: desks, cloth walls, sockets
- `rooms/doorways.rs` 336: The doors of the two lower storeys: which leaf belongs to which door, the frame it slides in, and the small lamp above it that says who may pass
- `rooms/release.rs` 53: What one sees of the emergency releases: the red handle in its green box, on the inner side of every locked door
- `rooms/grand.rs` 510: The grand piano in the penthouse: lacquer, an iron plate the colour of old gold, strings, a song on its stand
- `rooms/plan_labs.rs` 151: The second floor: laboratories, cells, the consent room and Project NULL: what stands where
- `rooms/look_labs.rs` 242: The second floor: laboratories, cells, the consent room and Project NULL: what it looks like
- `rooms/plan_archive.rs` 97: The third floor: archive, network room and the core: what stands where
- `rooms/look_archive.rs` 62: The third floor: archive, network room and the core: what it looks like
- `rooms/plan_garden.rs` 188: The fourth floor: garden, boardroom, bar, bridge and vault: what stands where
- `rooms/look_garden.rs` 1065: The fourth floor: garden, boardroom, bar, bridge and vault: what it looks like
- `rooms/plan_penthouse.rs` 319: The fifth floor: where Voss lives, and the roof around it: what stands where
- `rooms/look_penthouse.rs` 1308: The fifth floor: where Voss lives: what it looks like
- `rooms/look_roof.rs` 1171: The roof of the tower: machines, masts, felt and puddles
- `rooms/look_vault.rs` 646: The terrace in front of the tower, and the vault: where people sell what they remember, and where a few of them come back to look for it
- `rooms/joinery.rs` 952: Fine joinery: floors of single planks and slabs, panelled walls, books, bottles, lampshades
- `rooms/stemware.rs` 117: Drinking glasses that one can see through: tumblers and glasses on a stem, full or empty
- `rooms/plan_under.rs` 581: Below the street: station, maintenance, generator hall, sump and kennel: what stands where
- `rooms/look_under.rs` 63: Below the street: station, maintenance, generator hall, sump and kennel: what it looks like
- `rooms/look_hall.rs` 1844: The generator hall as one sees it: two turbines, their pipes, the switchgear and the cabin
- `rooms/look_sump.rs` 261: The sump below the generator hall: a basin where all the water of the tower ends up
- `rooms/look_station.rs` 968: Meridian station: a tiled platform, a flooded track, two dark tunnels and a kiosk
- `rooms/look_carriage.rs` 516: The last train: a carriage that stopped at the station forty years ago and has rusted since
- `rooms/look_camp.rs` 326: The camp on the platform: a tent, beds on pallets, washing, and light from what can be found
- `rooms/plan_works.rs` 186: Maintenance, the changing room, the goods lift and the old kennels: what stands where
- `rooms/look_works.rs` 695: The maintenance corridor as one sees it: pipes, cables, lockers, drums and a blocked channel
- `rooms/look_service.rs` 735: The changing room, the goods lift and the old kennels as one sees them
- `rooms/look_plant.rs` 434: Machines that hum in corners of the tower, containers in the streets, the pod, the candles
- `rooms/ironwork.rs` 1332: A fitter's tools: bent pipes, flanges, bolts, valves, gauges, motors, gratings and castings

## Things that react

- `world.rs` 929: The machinery of the district: power, doors, lifts, cameras, glass, fuel, fire and water, plus everything the player can do with the USE key
- `latch.rs` 526: The way out: every locked door opens from the inside, whoever closed it, and a lift without power lets itself down to the next storey
- `piano.rs` 560: Playing the grand piano in the penthouse: sitting down, which key is which note, and who listens
- `pianist.rs` 212: Which finger strikes which key while the player sits at the grand piano
- `alphabet.rs` 48: The city writes in the Latin alphabet: a check that no other writing comes back
- `blaze.rs` 726: Fire that spreads, and what puts it out
- `sprinkle.rs` 351: Sprinklers, wet floors and the fire alarm
- `steam.rs` 290: Steam: from grates in the street, and from the valves of old pipes
- `hearth.rs` 191: Fires in old oil drums, and the people who live around them
- `loads.rs` 680: Heavy things on long cables: cargo below a crane arm, scrap on an electromagnet, a chandelier, and a cage of memories in the middle of the atrium
- `vending.rs` 209: Vending machines: SLAKE and MNEMO, the two drinks everybody in the city can afford
- `motor.rs` 375: Parked cars, and their alarms
- `storm.rs` 151: The thunderstorm over the city
- `incidents.rs` 201: Chains of events, checked without a window: a power cut and everything it causes, people noticing that something is wrong, and the long way to end th…
- `stains.rs` 968: Blood, and where it ends up
- `glimmer.rs` 316: Which things Ghostwire could take from here, and how strongly they show it

## Turning boxes into architecture

- `geometry.rs` 913: Batch collects corners, four per face, Mesh is a batch on the graphics card, and Stream one that changes in every picture
- `distant.rs` 645: What scenery looks like from afar: the same shapes with far fewer corners
- `mesh.rs` 963: Shapes for the older, simple people and their gear, and tools the newer code still uses: tube, oval, milled for a block with bevelled edges, cross an…
- `surface.rs` 124: Pictures on surfaces: loads the procedural and the photographed textures into their units
- `paving.rs` 825: What the streets are paved with: asphalt of three ages, gutters, slabs, iron lids, worn paint, cracks, and where the rain stays standing
- `fittings.rs` 1222: Turns the plain boxes of the level into architecture and furniture
- `carpenter.rs` 349: A carpenter's tools: boards with rounded edges, turned legs, cushions, cables that sag
- `outfit.rs` 743: What the furniture of backrooms.rs looks like
- `stacks.rs` 741: The buildings between the street and the headquarters: cooling stacks, hanging decks, the terrace, and the sealed gates at the edge of the platform
- `tenement.rs` 570: Lethe House and the crane, in detail
- `rigging.rs` 621: What the loads of loads.rs look like: the rope or chain, what hangs on it, and the pieces that are left when it has come down
- `wiring.rs` 349: What runs along bare walls: conduits, water pipes, loose cable, and the boxes they end in
- `fixings.rs` 420: What is fixed to walls below eye level: switches beside doors, sockets, cable trunking, the rail that keeps trolleys off the paint, and whatever some…
- `scraps.rs` 770: What nobody sweeps up: butts beside a door, a cup against the wall, the letter somebody dropped and ten others stepped on
- `rungs.rs` 308: What the climbable things of pipes.rs look like
- `sheetmetal.rs` 221: What the airways look like (airways.rs says where they are)
- `props.rs` 76: Barrels and generators: photographed models that stand in the street until they explode
- `pickups.rs` 496: Models for the things to pick up
- `litter.rs` 448: Draws what clutter.rs has put into the level: about fifty kinds of furniture, tools and rubbish, from photographed models (tools/pack_clutter.py)
- `garage.rs` 507: Draws everything on wheels in the streets: wet paint, glass one can look through, rust
- `backstreet.rs` 549: What people in the streets have put up themselves: market stalls of poles and tin, cloth that hangs in folds, lamps on a wire, the greasy hood above…
- `ironwork.rs` 958: Sheet metal in the streets: roller shutters, the casings of the blowers, switch cabinets, lamp troughs, the gate above the underpass
- `signwriter.rs` 275: Letters painted on walls, and the cheap displays of the streets
- `freight.rs` 281: The crates that Impulse throws about: planks on battens, iron on the corners, a rope to carry them by, and words sprayed on through a stencil
- `slender.rs` 110: Thin things with as few corners as the eye needs: cables, rings, wires, rods
- `neon.rs` 242: Neon signs: bent glass tubes, their glow on the wall behind, and lit letters
- `assets.rs` 339: Offline asset formats produced by tools/pack_assets.py

## Drawing a picture

- `render.rs` 2631: The window, what the keys and the mouse do, and the order in which a picture is drawn
- `light.rs` 381: Full-quality scene targets
- `hall.rs` 1381: Draws the headquarters, the streets around it and the undercity
- `city.rs` 560: Puts the city around the platform together and draws it: towers, low roofs, bridges, struts, cables, and the motorways far below
- `post.rs` 254: The last steps before a picture reaches the screen: eyes that get used to the dark, a glow around bright things, colours for the display (lens.frag),…
- `steady.rs` 349: Calm edges: thin cables, fences and railings no longer crawl when the camera moves
- `lamps.rs` 620: Chooses which lamps shine on what
- `beacon.rs` 221: The status lights on guards and machines: the soft halo around a small, bright lamp
- `cityglow.rs` 268: The light of the city: what shines between the towers, what it falls on, and how it fills the air
- `fixtures.rs` 1004: Every lamp as something one could buy: troughs with tubes, enamelled shades, bulkhead lamps in a cage, lamps on a wire across the street
- `murk.rs` 460: Light that hangs in the air: the haze around every lamp
- `bake.rs` 1004: Works out, once at start-up, where the light of every lamp ends up
- `gleam.rs` 325: What glows without being a lamp lights its surroundings too: neon signs, strips of light, screens, lit windows and the bright columns of the tower
- `traces.rs` 186: Traces of use: where feet have worn the floor, and what hands have touched
- `skins.rs` 288: Photographed skins of floors and walls, and the dirt that lies on them
- `shades.rs` 339: Shadows of people, crates, drones and hanging loads in the light of lamps
- `contact.rs` 239: Contact shadows: the small dark places where something touches the floor
- `beams.rs` 263: Draws the flashlights of torch.rs
- `echo.rs` 109: Reflections on floors, puddles and polished walls indoors
- `puddle.rs` 189: What the wet streets mirror
- `hidden.rs` 347: Saves the graphics card from painting walls nobody can see
- `storeys.rs` 109: Leaves out furniture and walls on other floors of the tower, when the floor in between hides them
- `screens.rs` 134: Which things stand behind the walls and floors of the tower, so that nobody has to draw them
- `meter.rs` 136: A stopwatch for the parts of a picture, only used while measuring (--benchmark with --profile-passes, or --tour with --meter)
- `hud.rs` 1264: Everything drawn flat on top of the 3D picture: status bars, markers, prompts, documents and menus
- `concert.rs` 60: What the display shows at the grand piano: one quiet line of help, and on the keys the names of the computer's keys that play them
- `callout.rs` 142: The words beside the crosshair while a Glitch is aimed: how far it goes, and what is special about the place where it ends
- `letters.rs` 149: Text on the flat overlay, in a real typeface at any size
- `testing.rs` 203: The page TESTING of the pause menu, and the small label that tells what is on

## Windows and mirrors

- `glazing.rs` 278: Which glass stands where
- `frames.rs` 404: Frames of windows: what holds the glass, and what is left when it is gone
- `panes.rs` 421: Draws the glass of all windows: glazing.rs says what stands where, frames.rs what holds it
- `mirrored.rs` 547: The true mirror picture in the window that matters most: the room, the people in it and the player, as clean glass throws them back
- `outlook.rs` 257: What can be seen in the glass of every window
- `enamel.rs` 232: What is printed, written and stuck on the glass of windows, and how dirty it is
- `looking_glass.rs` 311: Mirrors that really show the room, and the player in it

## Effects

- `arclight.rs` 873: Draws the arc of arc.rs: a channel of light from the launcher to its target
- `blasts.rs` 320: Draws the shock waves of shock.rs: the front of an Impulse, the fire and smoke of an explosion, and the dust both of them push along the ground
- `flames.rs` 295: Draws what blaze.rs and sprinkle.rs work out: flames, smoke, extinguisher powder, water from the ceiling, the nozzles it comes from, and the marks al…
- `plumes.rs` 398: Draws the steam of steam.rs, the iron it comes out of, and the fires of hearth.rs
- `breeze.rs` 82: Wind for small things that hang: washing on its lines, paper lanterns, the cloths in the doors of Market Row
- `splatter.rs` 248: Draws the blood of stains.rs: the marks on floors and walls, and the drops on their way there
- `gore.rs` 195: A drop kill through the player's own eyes: on the way down everything but the victim streaks past, and when the blade goes in, some blood gets into t…
- `shards.rs` 2517: Broken glass: what a blow does to a pane, the way of every piece to the floor, and the litter that crunches under a boot
- `splinters.rs` 1205: Draws broken glass: the pieces of shards.rs in the air, on the floor and in the frame
- `cracks.rs` 463: Where the cracks run when a pane breaks: how each of the three kinds of glass comes apart, as flat outlines on the sheet
- `wade.rs` 295: Somebody goes through glass while it breaks: a body that is thrown, a guard, the player
- `ledges.rs` 154: On what broken glass can land: the parts of furniture, machines and buildings that are really there for the eye
- `streak.rs` 181: The smear behind a fast blade
- `gravity.rs` 158: Impulse, as the whole screen sees it: a ball of bent space gathers in front of the palm, tears loose, flies along the aim and bends the light of ever…
- `rift.rs` 443: The clock of a Glitch
- `nightmare.rs` 636: Glitch, as the whole screen sees it: the picture falls apart into data and is put together again at the other end
- `marker.rs` 1001: The Glitch marker: what one has to know about the place where a jump would end
- `cipher.rs` 367: Keeps time for the mist at the target of a Glitch: a signal that nobody can decrypt
- `mist.rs` 718: The mist at the target of a Glitch: the player, already on the way there, and nobody can read them yet
- `fault.rs` 168: What is broken about the Glitch marker right now: which parts are off their place, how far apart the colours are, and where the shards fly
- `sights.rs` 285: Draws what hijacked cameras (scan.rs) and trackers show through walls: people as a scan with their bones inside, machines as a wire frame, a mark tow…
- `feed.rs` 249: Words and numbers about cameras: the small count beside the status bars while hijacked cameras watch for the player, distances of people behind walls…
- `glow.rs` 147: The faint light on things that Ghostwire could take from here
- `hologram.rs` 288: Draws the player as a hologram while BLACKOUT is active

## People on screen

- `actor.rs` 2771: Draws animated people
- `thin.rs` 188: Coarser meshes for people and machines far away, worked out while the game starts
- `roots.rs` 134: Hair that grows out of a head: which colour the scalp has below every strand
- `squad.rs` 216: The guards as they really look: photographed uniforms with modelled armour, all in one file
- `habit.rs` 500: What people do while they do nothing, and what makes one person different from the next
- `soles.rs` 153: Feet that step: somebody who turns on the spot lifts one foot after the other
- `telephone.rs` 122: The telephone somebody reads while waiting: a slab of glass in the right hand, whose display lights the face above it
- `worklight.rs` 101: The flashlight of a technician: a small lamp with its head at a right angle, clipped to the left side of the chest
- `motion.rs` 456: What a character is doing, as plain data the simulation owns
- `gait.rs` 181: Visual pose derived from resolved fixed-step movement
- `skin.rs` 291: The patrol uniform uses the lower part of the imported walking rig
- `armor.rs` 850: Hard armour and weapons for security characters
- `throes.rs` 68: What a person shows of their last second, beyond where the joints are: fists, eyes, the lights of the armour, and the weapon or umbrella that slips o…
- `hero.rs` 2024: NULL, the player: one skinned body for the third person and the shadow, and a pair of arms for the first person
- `poise.rs` 724: What the player's own body is doing, beyond the legs
- `ownbody.rs` 748: The player's own body, as seen when looking down in first person
- `machines.rs` 293: Surveillance cameras, sentry guns and drones as they really look: housings with screws, seams, cables, glass and years of weather on them

## The player's arms

- `arms.rs` 446: The player's arms in front of the camera: a skeleton of their own with five real fingers per hand
- `arm_left.rs` 535: The left arm in front of the camera: at rest, the launcher, and the powers
- `arm_right.rs` 252: The right arm in front of the camera: the blade, bottles and cans
- `arm_climb.rs` 52: Both arms in front of the camera while climbing: ladders, pipes, chains, ropes, ledges
- `lefthand.rs` 208: What the left hand is up to, and since when
- `righthand.rs` 172: What the right hand has in it, as the player sees it
- `shove.rs` 139: The gesture of Impulse, made of code instead of a recorded clip
- `heft.rs` 219: How the player heaves a body off the shoulder: both arms, made of code instead of a recorded clip, like Impulse in shove.rs
- `grasp.rs` 160: Bends the player's arms and legs until hands and feet are on what is being climbed
- `clinch.rs` 600: Hands on a victim: the player's arms during a drop assassination
- `raised.rs` 133: The blade raised in a fall, and the cut across the ground at the end of it
- `headlock.rs` 86: The sleeper hold on somebody who stands: one arm around the throat, the other hand pressing the head into it
- `knifework.rs` 302: Hands and steel during an assassination from behind (assassin.rs)
- `keywork.rs` 185: The player's hands on the keys of the grand piano
- `launcher.rs` 1291: VECTOR, the launcher on the inside of the player's left wrist: its shape, its moving parts and its lights
- `sleeve.rs` 158: The outline of the player's left forearm, read from the mesh that is really drawn
- `arsenal.rs` 225: The player's two weapons, in real sizes

## Sound

- `audio.rs` 461: Everything the player hears
- `listen.rs` 391: Describes the player's surroundings to the sound system, once per frame
- `audio/bank.rs` 144: The recordings, built into the executable
- `audio/cues.rs` 393: What each game event sounds like
- `audio/voice.rs` 195: One playing recording, and how it is placed around the listener
- `audio/mixer.rs` 327: Brings every source together and shapes the final output
- `audio/dsp.rs` 181: Small signal-processing parts shared by the rest of the audio code
- `audio/reverb.rs` 105: Echoes of the space the player is standing in
- `audio/beds.rs` 505: Continuous sound of the surroundings: weather, city, building and machines
- `audio/far.rs` 309: The rest of the city: what happens many streets away
- `audio/arcing.rs` 145: The ARC while it burns: from the launcher on the wrist, and from whoever it holds
- `audio/rush.rs` 72: Wind in the ears of somebody who falls, or rides down a rope
- `audio/piano.rs` 490: The grand piano, as an instrument that is played
- `audio/grand.rs` 381: Unpacks the recordings of the grand piano
- `audio/score.rs` 521: The soundtrack: four recorded pieces, one for each level of danger, blended as it changes
- `audio/speaker.rs` 124: Keeps the sound card fed from a thread of its own
- `audio/tests.rs` 1102: Checks on the finished output

## Pictures and scripts for checks

- `tour.rs` 1836: --tour: photographs the whole mission for visual checks
- `footage.rs` 144: Films of the places in tour.rs, and how much light the Glitch marker gives off in every picture of such a film
- `portrait.rs` 2254: Portraits of the player, for visual checks
- `folk.rs` 316: Films of people who are only there: waiting, talking, walking, turning
- `arcshots.rs` 170: Portrait shots of the electric arc (arc.rs, arclight.rs)
- `breakage.rs` 201: Breaking glass: films and pictures of what shards.rs and splinters.rs make of it
- `ambush.rs` 171: Films of the assassinations from behind, through the player's eyes and from outside
- `duet.rs` 171: Both hands at once: films of what happens when one hand is still busy and the other one begins
- `together.rs` 658: Tests for both hands at once
- `rehearsal.rs` 778: --play: the game played by a script, to find out what happens without a hand on the mouse and without compiling anything
- `missions.rs` 300: The whole mission from the first step to the landing pad, with real keys: three ways into the tower, both endings, and everybody at their posts
- `stress.rs` 953: Somebody without a plan plays for hours: random keys from everywhere, with everything the player can own, and saves in between
- `stage.rs` 470: --cast: photographs the characters for visual checks
- `title.rs` 165: The scenes behind the title screen: NULL somewhere in the district, filmed by a slowly moving camera, with the real mission going on around them
- `briefing.rs` 83: A small card with the most important keys

## Not sorted yet (add them to AREAS in dev/peek)

- `alleyway.rs` 100: A measurement: how often somebody who walks through the canteen and up the west alley is noticed
- `aside.rs` 84: Moves the body seen from outside away from a crate or wall it slides along
- `audio/balance.rs` 149: Weighs the sounds that decide a fight against rain, machines and a shot: steps of a guard, calls of a team, cuts, the launcher, a radio
- `audio/drift.rs` 257: Machines and water that never sound the same twice: fans, servers, steam, showers, pipes and fire out of a few seconds of recording each, without a l…
- `audio/shimmer.rs` 211: The faint electric shimmer of the mist at the target of a Glitch, for as long as one aims
- `audio/skid.rs` 185: The sound of a slide, for as long as the slide lasts
- `audio/stations.rs` 320: What the radios of the city play (radio.rs): four stations, one recorded and three calculated
- `audio/winch.rs` 214: The winch of the grapple on the left wrist, for as long as its line runs
- `bearing.rs` 518: Hands on the weapon, and what mood does to a back: drill.rs laid over the recordings
- `behind.rs` 254: Which pieces of scenery lie wholly behind one flat wall, so that not even a question about them is needed
- `between.rs` 370: Smooth movement on fast displays: pictures between two steps of the simulation
- `blindspots.rs` 357: Eyes in the ceiling: searches the whole mission for places where the eyes of the player would be inside something that is drawn: a vault that hangs l…
- `button.rs` 82: The panic button of the director: when he runs from the player, the alarm of the house goes a moment later
- `cabinet.rs` 286: The arcade machine in the Lantern Arcade: stepping up to it, playing MOTH, and letting go of it
- `claw.rs` 146: The claw of the grapple: a model of three folding fingers around a steel point
- `closer.rs` 40: How near things look through the lens in the mask, for everything that saves work far away
- `debrief.rs` 396: The page after the mission: how it was played, what was found, and the best of all times
- `departure.rs` 119: The last second of the mission: USE on the pad, a step towards the car that hovers there, and the picture goes dark before the page with the results
- `doorbell.rs` 75: Starts the game the way a player does, and says whether it opens: --start, for dev/start
- `doubts.rs` 286: Doubts: tests by somebody who did not build the thing, about what its builder did not try
- `doubts16.rs` 209: Doubts about the slide and the sprint: tests by somebody who did not build them, about what their builders did not try
- `doubts17.rs` 319: More doubts about the slide and the sprint: fast displays, the launcher, the ways out by a power, and the legs that find their run again
- `doubts18.rs` 428: Last doubts about the slide and the sprint: the ways out of a slide at real places, slides in a chain against the old rules, slow displays and the pa…
- `doubts19.rs` 164: A look at the slide and the sprint where no round looked: dying in a slide and beginning again, a body on the shoulder, the edge of a roof, the real…
- `doubts20.rs` 359: A look for holes in three things merged on one day: the slide out of a sprint jump, the blade turned along the forearm at a sprint, and the boot of t…
- `doubts21.rs` 206: A look for holes in CROUCH pressed anew in a slide, which ends it in a crouch at once
- `doubts22.rs` 332: A look for holes in the head of a jump and in the half second after a slide was dug in
- `drill.rs` 604: How guards and frightened people carry themselves: how far the weapon is up, where head, chest and muzzle point, and how heavy all of it is
- `drillshots.rs` 205: Films of guards at work: on patrol, startled, searching, firing, striking, being hit, and of people who are afraid
- `duel.rs` 245: The player against one, two, three or five guards, hundreds of times: a measurement
- `evening.rs` 666: What the director does in his own rooms: he writes, leans back and rubs his eyes, takes a book from the shelf and reads in it, pours himself a drink,…
- `farlines.rs` 127: Keeps cables and railings in one piece from afar in low quality, where nothing averages the pictures
- `flashshade.rs` 219: Shadows of the one flash at a time: a shot, the arc, an explosion, a burning puddle
- `footwork.rs` 541: Setting off, stopping and turning round on the spot, as people really did it in front of a camera
- `gaits.rs` 563: The recordings of people who walk and run, laid over whatever else they do
- `gearshots.rs` 263: Portrait shots of the grapple (grapple.rs, tether.rs) and of the lens in the mask (optic.rs, oculus.rs)
- `glide.rs` 140: How far the player's body is down in a slide, for the picture of it
- `gloves.rs` 116: The hands of the player seen from outside: the ones with five fingers that the first person has in front of the camera, in place of the old mittens o…
- `grapple.rs` 1543: The line of the launcher, round GRAPPLE: a claw that flies, bites, and pulls
- `hangs.rs` 59: Ducts and trays beside a wall rest on an angle of steel instead of hanging on a rod there
- `headroom.rs` 122: Keeps the eyes out of the ceiling
- `hem.rs` 174: Keeps the tails of the player's coat out of walls and furniture
- `hideouts.rs` 127: Where a sleeper can be put away: a measurement of every storey of the tower
- `honest.rs` 526: The mission played honestly by script: three ways from the street to Voss and out, and nobody is told to look away
- `hooksign.rs` 154: The sign of the grapple beside the crosshair: does the claw reach that, and what comes of it?
- `kept.rs` 348: The light worked out by bake.rs is kept on the disk, so that only the first start has to wait for it
- `landslide.rs` 427: A sprint jump that lands in a slide: tests of the rule, one for each way it could go wrong
- `loading.rs` 259: From the start of the program to its first picture: the shaders go to the graphics driver all at once, and a quiet picture says how far everything is
- `lowrift.rs` 131: Glitch in low quality: the picture falls apart into the same data as in FULL
- `magnified.rs` 170: What the lens in the mask writes on the picture: the crosshair of the launcher in its middle, how many metres away that is, which round is loaded, ho…
- `meetings.rs` 249: Tests for two keys that meet: one pressed within a tenth of a second of the other, in every position a body can be in, with the real key table
- `mercy.rs` 355: Mercy: what it earns to put guards to sleep instead of killing them, and why that is the harder way
- `moth.rs` 807: MOTH, the game inside the arcade machine: a moth, eight lamps a night, and bats
- `newcomer.rs` 90: The first minute as somebody plays it who has never played: straight up the street, or stopping to read the first warning
- `oculus.rs` 150: The picture of the lens in the mask: glass that swings in front of the eye, a ring of metal around it, and an iris that breathes when the wheel turns
- `optic.rs` 374: The lens in the mask: hold SPRINT and turn the wheel to look closer, up to eight times
- `ownshade.rs` 381: Shadows that people throw on themselves: the arm on the chest, the chin on the neck, the helmet on the shoulders, the launcher on the player's own sl…
- `pace.rs` 254: How many pixels are drawn, so that the picture stays fluent: the options RESOLUTION and AUTO
- `radio.rs` 310: The radios of the city: turning the dial, what a loud one covers up, and who comes to switch it off
- `rooms/dial.rs` 56: The lit scale of a radio that is on, and the pointer that slides to the next station
- `rooms/look_rooftop.rs` 192: The top of the house on the roof: a cooling unit, a tray of cables, a hatch, a lamp, puddles
- `rooms/plan_upper.rs` 100: Traces of people in the bare corners of the upper storeys: what was left by the lifts, in the long corridors and in the ward
- `rooms/snapped.rs` 57: Dead tube lamps that hang from one wire: a solid for each in the lower storeys, so that no head gets into one
- `rooms/soffits.rs` 232: Ceilings that hang lower than the slab above them: vaults, tunnels, tiles, slats and beams
- `rooms/tube.rs` 109: What the two arcade machines show: the picture of MOTH, dot by dot, on a tube with a dark mask
- `runner.rs` 159: A measurement: how often and how fast guards catch somebody who runs through the tower, with teams and without
- `silhouette.rs` 168: Measures how well the box that rounds are tested against (stature.rs) fits the body that is drawn
- `skid.rs` 790: What the ground gives back to somebody who slides over it or runs hard: spray on the wet street, a scuff of dust indoors
- `slots.rs` 161: Which picture sits where on the graphics card: the only place that gives out the numbers
- `spyglass.rs` 207: The spyglass in the penthouse: USE puts an eye to it, and any key takes it away again
- `stature.rs` 197: How much room a person takes up for a round: as tall as the posture they are in, with a head that is narrower than the shoulders
- `stray.rs` 981: What becomes of a claw of the grapple that has missed: it falls, and holds on to what it lands on
- `tackle.rs` 787: The quiet end of a high fall: crash into somebody, roll over with them once, get up
- `teamwork.rs` 1225: Guards as a team: one holds the player's last place under his aim, one comes round by another way, one waits at the door that the player would leave…
- `tether.rs` 352: Draws the grapple in the world: the braided line from the launcher to the claw, the claw on its end, and the marks that it leaves
- `tips.rs` 418: Help for new players, by situation: one quiet line the first time a power or a tool would be useful
- `towed.rs` 47: What the line of the grapple does to the left arm: it points at the claw, gives way when the line snaps tight, and trembles under the motor
- `tread.rs` 823: How everybody walks: a manner of their own, feet that stay where they came down, hips that follow the head
- `trigger.rs` 324: The trigger of the launcher is a fist: the arm is thrust at the target, and the round leaves at the moment the hand closes
- `vigil.rs` 560: What makes guards more than walking eyes: they look up while they search, they cover each other's backs, and they wonder about things that were not b…
- `wake.rs` 74: Draws what a slide leaves hanging in the air: thin streaks of fine water along both sides on the wet street, pale streaks of dust on dry stone
- `windows.rs` 84: Windows: the drawing functions are fetched by name once the window is there, the better of two graphics cards is asked for, and a crash leaves a note…
- `wrists.rs` 136: Where every part of the player's arms was a picture ago, so that they stay sharp in motion

## Shaders (GLSL 1.20)

- `actor.frag` 635: Several materials in one program so that an armoured guard is a single draw call
- `actor.vert` 99: Skinned characters
- `aftershock.glsl` 96: What stays behind after a Glitch: for a blink something in the world is wrong, away from where the player aims
- `air.frag` 100: What lies between the camera and the walls: gloom in corners, and haze in the beams of flashlights
- `arc.frag` 40: One stroke of the arc: white-hot in the middle, violet where it cools down
- `arc.vert` 11: Strokes of light, see arclight.rs
- `beams.vert` 10: Shadow maps of the flashlights: draws the world as one lamp sees it
- `car.frag` 189: Wet paint, window glass, lamp lenses and rust: everything on wheels, drawn by garage.rs
- `car.vert` 23: Vehicles: leaning on their stand, turned, then put in their place
- `city.frag` 540: The towers around the platform with their windows, balconies and screens, and the bridges to them
- `city.vert` 14: The city around the platform (city.rs)
- `cityair.glsl` 107: The air between the towers (cityglow.rs): rain and smoke that catch the light of screens and signs, of the streets far below, and the clouds that han…
- `contact.frag` 16: The dark seam where something touches the floor: a bar with a soft rim
- `crimson.glsl` 10: The colour of blood, the same on floors, people and steel: what sky and walls throw back from it all over would only make it grey, so that is held do…
- `echo.frag` 20: Keeps the picture for the reflections of the next frame (echo.rs): half as large, colour in rgb and the distance along the line of sight in alpha
- `echo.glsl` 96: Reflections found in the picture of the last frame, see echo.rs
- `feed.glsl` 33: The picture of a hijacked camera, as the player sees it while looking through it: a cheap wide lens, scan lines, noise and a colder colour
- `gash.glsl` 90: Blood on a person: where the blade went in it soaks the cloth, and from there it is thrown over the shoulders and the helmet
- `glass.frag` 785: The glass of windows: what is mirrored in it, what sticks to it, and what one sees through it
- `glass.glsl` 116: How glass looks, for whatever is made of it: the panes of windows (glass.frag) and what is left of them on the floor
- `glass.vert` 11: The panes of windows (panes.rs)
- `glitchink.glsl` 11: The three colours of a Glitch, as the display shows them: ice, acid and hot pink
- `gore.glsl` 95: A drop kill through the player's own eyes: on the way down everything but the victim streaks past, and after the blow some blood hangs at the very bo…
- `gravity.glsl` 156: How Impulse bends space, and how other shock waves shake the picture
- `grow.frag` 15: Double a picture with a soft 3x3 brush
- `hall.frag` 734: Interiors, streets and machines
- `hall.vert` 43: Everything drawn by hall.rs
- `halos.frag` 21: The air of the city in small (halos.rs): one layer for each of six distances, one with the sky, and one with everything that shines on the way there
- `haze.glsl` 16: Night air between the towers, in linear light
- `heaven.frag` 103: Night sky over the city: low clouds, lit from below by the streets, and in front of them the rows of towers that are too far away to be built
- `hologram.frag` 129: The player as a hologram (BLACKOUT), second half: lays the sheet that hologram.rs had drawn (see veil.glsl for what is on it) over the picture
- `laid.glsl` 57: Floors that somebody laid: boards and slabs, every one of them a little different from its neighbours
- `lampglass.glsl` 65: How things look that give off light themselves: the glass of lamps, and strips of light
- `ledwall.glsl` 82: What the big screens of the city show (ledwall.rs): people, in 160 x 240 points of light and in the one colour of their advertisement
- `lens.frag` 126: From the finished scene to what the eye sees: exposure, glow, haze, a dirty visor, the pictures of Glitch, Impulse and cameras (inserted below), and…
- `lighting.glsl` 423: The strongest lamps near whatever is being drawn, chosen by lamps.rs
- `litter.frag` 107: Bins, boxes, tools and paperwork, drawn by litter.rs
- `litter.vert` 19: Furniture and litter: turned around the vertical axis, then put in its place
- `looking_glass.frag` 44: An old mirror: the picture drawn from behind the glass (looking_glass.rs), a little dark and green, with the silver coming off along the edges
- `marker.frag` 116: The signs of the Glitch marker: thin lines in the colours of the jump, with a dark seam
- `marker.vert` 11: Shared by the signs of the Glitch marker and the mist that rises from it (marker.frag, mist.frag): both are cut into quads whose three spare inputs s…
- `masonry.glsl` 307: Walls put together from pieces: bricks in mortar, tiles in grout, corrugated sheet
- `measure.frag` 21: How bright is this picture?
- `metal.frag` 290: Weapons, gear and the simple people: worn steel, leather, the lights of the launcher, rain and blood on the blade
- `mirror.frag` 70: What the road mirrors, with the light that belongs to it
- `mist.frag` 109: The mist at the target of a Glitch (mist.rs): small squares that rise from the mark on the floor in whole steps, as if somebody were being sent there…
- `murk.frag` 87: The haze around one lamp: how much of its light is scattered towards the eye on the way to whatever is behind it
- `murk.vert` 20: The part of the picture in which one lamp's haze can be seen
- `murk_calm.frag` 21: Calm the picture of murk.frag: average four neighbours along one direction, but only those at about the same distance, so that no haze leaks around t…
- `neon.frag` 65: Neon signs (neon.rs): the light of glass tubes, added to what is behind them
- `neon.vert` 13: Neon signs (neon.rs)
- `nightmare.glsl` 697: What Glitch does to the whole picture while the player is between two places
- `nooks.frag` 58: Where little light gets in: corners, the gap below a cupboard, folds
- `oculus.frag` 119: The lens in the mask, see oculus.rs: what is behind the glass is sharp, bends only at the edge, and splits into colours there
- `oculus.vert` 8: The lens in the mask covers the finished picture, so its corners are given directly
- `ownshade.glsl` 11: The shadow somebody throws on themselves (ownshade.rs): a small picture of one body, as the strongest lamp there sees it
- `prints.glsl` 274: Everything flat that is too fine to be built: labels, screens, the fronts of servers and instruments
- `prop.frag` 65: Barrels and generators (props.rs), and what years on a wet street did to each of them
- `rain.frag` 32: A streak of falling water, or the crown where one has hit something (downpour.rs)
- `rain.vert` 112: Falling rain (downpour.rs)
- `reflection.frag` 19: The street as its own mirror sees it: rough colours in linear light, without any lamps
- `road.frag` 176: The ground outside: photographed asphalt, slabs and iron lids, what weather and traffic did to them, and a film of water that mirrors the street
- `road.vert` 23: The ground outside, as paving.rs lays it: places as they are, and beside them what the other shaders do not need
- `scan.glsl` 21: People seen through a wall by a hijacked camera or a tracker (scan.rs, sights.rs)
- `shades.glsl` 122: Shadows of everything that moves: people, crates, drones, hanging loads
- `shadow.glsl` 7: Parallel projection along the key light
- `shards.frag` 601: Broken glass, drawn by splinters.rs
- `shards.vert` 126: Broken glass (splinters.rs)
- `shrink.frag` 31: Halve a picture for the glow
- `smear.frag` 20: One streak of the wet road: the picture half as large, blurred up and down but hardly sideways
- `smooth.frag` 107: The last step: from the finished picture to the window
- `soothe.frag` 19: Calm the picture of nooks.frag: average four neighbours along one direction, but only those at about the same distance, so that no gloom leaks around…
- `spray.frag` 44: A drop of blood or water in the air
- `spray.vert` 11: Drops in the air, each a rectangle along the way it flies (splatter.rs)
- `stains.frag` 214: Blood on floors and walls, drawn by splatter.rs
- `stains.vert` 58: Blood where it has landed: one rectangle for each mark, see splatter.rs
- `steady.frag` 205: Averages this picture with the ones before it
- `storm.glsl` 13: Lightning, as set by storm.rs
- `streak.frag` 35: The light a fast blade drags behind it: a bright rim right behind the edge, a hair-thin line from the point, two faint after-images of the steel, and…
- `suit.glsl` 176: The player's suit
- `surfaces.glsl` 1277: What floors, walls, ceilings and metal are made of, how they were put together, and what happened to them since
- `tether.frag` 59: The line of the grapple, see tether.rs: a braided steel rope with a thin light in its core
- `tether.vert` 9
- `torch.glsl` 19: Flashlights of the guards (torch.rs, beams.rs)
- `traffic.frag` 73: Cars, trains, birds and drones as dark shapes, and in a second pass their light: lamps, beams in the rain, trails on the wet road, and steam (traffic…
- `traffic.vert` 121: Everything that moves between the towers (traffic.rs)
- `underneath.frag` 15: The soft shadow underneath a thing that stands on the floor, drawn by litter.rs
- `veil.glsl` 64: The player as a hologram (BLACKOUT), first half
- `visitors.glsl` 773: Who looks back in the third beat of a Glitch
- `water.glsl` 84: Still water below a roof: what it mirrors, the rings where something drips into it, and the edge of a puddle on a floor
- `wet.frag` 77: The door of the vault, and everything the game draws freshly in each picture out of plain boxes and lights
- `world.vert` 24: Some floors of hall.vert lie in the same plane as the streets

## Scripts

- `tools/actor_gaits.py` 249: How people walk and run: the clips of gaits.nac
- `tools/actor_habits.py` 265: What people do while they do nothing: the clips of habits.nac
- `tools/actor_poses.py` 632: The clip library: one animation for each thing a character can do
- `tools/actor_rig.py` 338: Skeleton math and FBX sampling, shared by the avatar packer and pose library
- `tools/actor_shape.py` 173: Rounder outlines for photographed people
- `tools/actor_steps.py` 172: How people set off, stop and turn round on the spot: the clips of steps.nac
- `tools/arm_climb.py` 58: How the fingers hold on to things while climbing: ladders, pipes, chains, ropes, ledges
- `tools/arm_left.py` 365: The left arm in front of the camera: at rest, the launcher, and the powers
- `tools/arm_right.py` 510: The right arm in front of the camera: the blade, bottles and cans
- `tools/arm_shape.py` 194: Better sleeves and gloves for the arms in front of the camera
- `tools/check_geometry.py` 51: Compare deterministic GPU buffer and display-list renders without a display
- `tools/cut_view.py` 178: Draw a clip of the right arm as a film strip, without starting the game
- `tools/draw_litter.py` 134: Draw the paper and cardboard that lies on the streets, for tools/pack_street.py
- `tools/draw_posters.py` 200: Draw the posters, notices and graffiti of the city into source/posters/textures
- `tools/draw_prints.py` 2629: Everything flat in the laboratories and the archive: fronts of servers and instruments, screens, labels, notices and floors
- `tools/draw_signs.py` 348: Bend the neon signs of the city, and put them all into one picture
- `tools/draw_under.py` 461: Draw what is written, glued, sprayed and spilled below the street: five sheets of pictures
- `tools/extras.py` 315: More real furniture for the game: search two free collections, look at pictures, pack what fits
- `tools/fetch_actors.py` 69: Download and verify the Rocketbox sources that pack_actors.py needs
- `tools/fetch_assets.py` 202: Fetch the pinned licensed source set
- `tools/goods.py` 1831: Arranges what shops sell and people leave outside: crates of fruit, pots on a stove, notices
- `tools/guard_forms.py` 655: Shapes for armour and gear, made out of numbers: plates that follow a body, straps around an arm, tubes, turned parts, soft boxes
- `tools/guard_paint.py` 605: Paint for armour and gear: what a surface is made of, and what years of use did to it
- `tools/guard_shapes.py` 2120: What the guards wear and carry over their uniforms, part by part, for every rank
- `tools/hand_rig.py` 444: Hands with five real fingers, for the arms in front of the camera
- `tools/hand_view.py` 131: Draw hands from all sides, without starting the game
- `tools/machine_shapes.py` 397: The machines of the company: surveillance cameras, sentry guns and drones, made of the same shapes and paints as the gear of its guards (guard_forms.…
- `tools/pack_actors.py` 372: Convert the pinned Rocketbox avatars into the files src/actor.rs loads
- `tools/pack_assets.py` 128: Convert the verified Poly Haven sources into NULL's offline runtime formats
- `tools/pack_clutter.py` 412: Pack furniture and litter from Poly Haven into one file, packed/clutter.ncl
- `tools/pack_facades.py` 64: Pack the ambientCG tower fronts into block-compressed textures for the city
- `tools/pack_font.py` 69: Turn the typeface of the user interface into one picture the game can scale freely
- `tools/pack_guards.py` 657: Build everybody who wears a uniform of Voss Neural, and pack them into one file
- `tools/pack_machines.py` 56: Build the machines of the company and pack them into one file
- `tools/pack_music.py` 205: The music: four recordings, one for each level of danger, cut so that each can go round for ever
- `tools/pack_piano.py` 235: The grand piano on the fifth floor: 66 notes of a real one, made small enough for the program
- `tools/pack_player.py` 647: Build the player's body, NULL, from two Rocketbox avatars and a suit of our own
- `tools/pack_rig.py` 118: Pack the pinned Cesium Man GLB skeleton, weights and sampled walk matrices
- `tools/pack_sounds.py` 1684: Bake every sound the game embeds into one file, assets/sfx/bank.bin
- `tools/pack_speech.py` 146: Speak every line of assets/script.txt offline, and pack the result for the game
- `tools/pack_street.py` 150: Pack what the streets are paved with into one file, packed/street.ngd
- `tools/pack_surfaces.py` 271: Pack the photographed surfaces of buildings, and the dirt that lies on them
- `tools/pack_voices.py` 154: Generate the spoken lines offline with Piper, a local text-to-speech program
- `tools/pack_windows.py` 1192: What one sees through the windows of the city: rooms, corridors, offices and curtains
- `tools/player_poses.py` 653: Every animation of the player's body, NULL
- `tools/player_shapes.py` 340: Shapes that dress the player: a way to measure the body, straps, a belt and a coat
- `tools/prints.py` 82: Flat things for the packs of furniture: signs, posters, stains, drawings on the floor
- `tools/relabel.py` 227: Puts our own words on photographed things: the pay phone and the fire extinguisher
- `tools/relief.py` 359: Paints the fronts of machines: for every texel how far it stands out, and what it is made of
- `tools/screens.py` 87: Pictures for the big screens of the city, taken with the game's own people
- `tools/shape_doors.py` 699: The doors of the two lower storeys: painted steel, veneer, black glass, and those of the lift
- `tools/shape_ground.py` 2814: Everything with writing on it in the lobby and the offices: screens, notices, signs, keyboards
- `tools/shape_hall.py` 529: The north wall of the great hall: machines that give people their memories back, and the names of donors
- `tools/shape_home.py` 638: Make what no free model covers: rugs, curtains, a made bed, framed paintings
- `tools/suit_cloth.py` 309: The player's under-suit: woven muscle and ribbed joints, fitted to the body and painted
- `tools/suit_mask.py` 441: The player's face: a split mask, the turret of lenses over the right eye, the hood around it
- `tools/suit_plates.py` 376: The hard plates of the player's suit, from the shoulders to the boots, and the fingers
- `tools/suit_shapes.py` 431: Hard shells for the player's suit: panels cut to any outline, turned parts, hoses, facets
- `tools/tour.py` 46: Photograph the mission and build contact sheets
- `tools/vehicles.py` 729: Makes the vehicles of the streets from free models and scans

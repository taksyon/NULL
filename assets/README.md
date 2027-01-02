# NULL asset pipeline

The game uses the files in `packed/`. They are too big for git: `./get-assets.sh` in the main folder fetches them ready to use, and `packed.sha256` lists them with their checksums. No import tools are needed to play. The engine checks `NULL_ASSETS` for an explicit packed directory, then `assets/packed` beside the executable, then the development checkout. For distribution, copy the packed folder and credits with the binary. Use `--procedural` to bypass file loading and render simple collision proxies for the imported equipment.

## Rebuild from source

Run from the project root using Python 3.11+, ImageMagick 7 and meshoptimizer's `gltfpack`. The verified source set is about 90 MiB. The uncompressed runtime data takes about 194 MiB on disk.

    python3 -B tools/fetch_assets.py --check
    python3 -B tools/pack_assets.py
    python3 -B tools/pack_rig.py
    nix-shell --run 'python3 benchmark.py'

To restore missing or modified copies of the pinned sources, run `python3 -B tools/fetch_assets.py` with curl and network access. Local edits to these files will be replaced. Keep custom work in a separate directory. The normal build and importer do not download files.

## Adding a static asset

1. Keep source provenance and license information alongside the [credits](licenses/README.md). The download manifest currently targets Poly Haven. A catalog entry names a source directory and maps relative filenames to URLs, byte counts and MD5 checksums. The material needs `Diffuse`, `nor_gl` and `arm` filenames. ARM means occlusion, roughness and metalness in RGB order.
2. For a prop, set `mesh` to the glTF or GLB source. Prepare one opaque material atlas with UV0, vertex normals and a floor-level pivot in meters. The offline packer calls gltfpack with quantization disabled and expects a single baked static mesh. It skips transmissive primitives. Skins, animations, multiple independent material atlases and arbitrary scene graphs are outside this importer.
3. Repack. Register prop names and half extents in `Prop` and place them in `PROPS` in `src/main.rs`. The two prop types use units 10–13. Character leather uses 14–15. Bind textures per pass before adding more materials on the 16-unit GL target. For new architectural materials, register a sampler pair in `src/surface.rs` and assign the surface in `src/wet.frag`.
4. Check placement with the Rust tests. Inspect the equipment in frame 9 of `--capture --details` and repeat both hardware benchmarks. Each benchmark records a digest of the external asset set alongside the executable digest.

## Runtime formats

Integers and floats are little endian. NMT1 starts with four magic bytes and a u32 square dimension, followed by two tightly packed RGBA8 images in top-down row order. The first stores display-encoded RGB and ambient occlusion. The second stores OpenGL normal XY, roughness and metalness. The engine reconstructs normal Z and builds mipmaps on load.

NMS1 contains its four magic bytes, a u32 vertex count, a u32 index count, then 8 f32 values per vertex (position XYZ, normal XYZ, UV) and u32 triangle indices. The Rust loader validates lengths, finite attributes and index bounds before uploading an interleaved vertex buffer and 32-bit index buffer. Both the main and reflection passes reuse the same mesh for every placement of a prop type. The display-list fallback remains available through `--legacy-geometry`.

## Patrol animation

The dedicated rig packer expects the Cesium Man GLB identified in [rig.json](rig.json). The fetcher checks the size, Git blob ID and SHA-256. The NSK1 runtime file carries the weighted mesh and 48 poses sampled at 24 Hz for 19 joints. The Rust loader caches skinned poses shared by regular guards. Use frame 17 to inspect a stride and `--procedural` to compare the original gait. Keep the [CC BY attribution](licenses/README.md) with the packed rig.

## Sound effects

The same fetcher verifies 225 CC0 recordings listed in `sounds.json`. The [credits](licenses/README.md) name each author and page. Rebuild the sound bank with FFmpeg on PATH.

    python3 -B tools/fetch_assets.py --check
    python3 -B tools/pack_sounds.py

`tools/pack_sounds.py` describes how each sound is layered. The result, `sfx/bank.bin`, holds every clip as signed 16-bit mono samples. Rust embeds it at compile time, so rebuild after changing the mix. With `--new` it adds only the clips that are missing and leaves the others as they are. No sound files need to be installed beside the binary.

New or changed effects are brought to a fixed loudness, listed under `BALANCE`. Those numbers were measured from the mix that was balanced by ear in play. Change them only on purpose. `src/audio/cues.rs` sets how loud each event is in the game.

To add a recording, put it in `source/sounds/<pack>/` and give it an entry in `sounds.json` with its page, author, licence, size and SHA-256. Use CC0 only. Recordings that are not in `source/` yet can wait in another folder of the same layout: name it in `NULL_NEW_SOURCES`. The fetcher refuses download addresses it doesn't know.

## Music

The music is four recordings, one for each level of danger: `source/music/calm.mp3`, `noticed.mp3`, `searching.mp3` and `combat.mp3`, which are not in git. `tools/pack_music.py` cuts each so that it can go round for ever and writes `sfx/music.bin`, built into the program like the sound bank. Its header says what is in each piece, which bars are kept and how the joins are made. `src/audio/score.rs` plays all four from one clock and blends them as the danger changes. The three pieces of danger must share a tempo and bar lines (96 beats a minute, bars on whole multiples of 2.5 s): the program refuses a file in which they do not. `NULL_DEMO=score.wav dev/test -v demo_score` writes the music alone, through every level of danger and across every join.

To exercise the mixer and SDL without a display, run the development executable with `--sound-check`.

## Other files in `packed/`

| File | Contents | Made by |
| --- | --- | --- |
| `clutter.ncl` | Models and pictures of everything in `src/clutter.rs`, posters and paintings included | `tools/pack_clutter.py`, `tools/draw_posters.py` |
| `font.nfn` | Letters of the screen displays as distances to their outline | `tools/pack_font.py` |
| `relief.ndh` | How deep the joints of the materials are | `tools/pack_assets.py` |
| `skins.nsk` | Eight photographed floors and walls, sharp to a millimetre: colour compared with the average, gloss, slope. And seventy single bricks to build walls from. Without it `src/skins.rs` makes do with the older pictures | `tools/pack_surfaces.py` |
| `soil.nsl` | Twelve masks of dirt, chips, scratches and running water, sorted so that a threshold is a share of the surface. Without it they are invented at the start | `tools/pack_surfaces.py --soil` |
| `signs.nsg` | Neon signs as distances to their tubes | `tools/draw_signs.py` |

The header of each tool describes its format.

## Speech

`script.txt` holds every line that is spoken in the game, and says how to add one. Afterwards run `tools/pack_speech.py` with the folder of the Kokoro model from `voices.json`. It speaks only what is new and writes `sfx/speech.bin`. The game stops at the start and names the line if a recording is missing.

## People

`packed/*.nac` holds fourteen avatars, `clips.nac`, the animation library they share, and `habits.nac`, what they do while they wait. Rebuilding needs Blender 4.2 or newer, ImageMagick 7 and about 1.8 GB of sources, which are not part of the project.

    python3 -B tools/fetch_actors.py
    blender -b --factory-startup --disable-autoexec -P tools/pack_actors.py --

Both tools take another source directory as an argument. After changing a pose, pass the directory and `clips` to the packer to rebuild only the animations. The header of `tools/pack_actors.py` documents both file layouts.

- `tools/actor_rig.py` reads skeletons and motion capture, and provides the IK used for posing.
- `tools/actor_poses.py` lists every clip and defines the hand-made ones.
- `src/motion.rs` decides what a character is doing and how far into a step they are.
- `tools/actor_shape.py` rounds off heads and collars, combs hair so that it lies on the skull, and makes a coarser mesh for whoever is far away.
- `tools/actor_habits.py` lists the recordings of coughs, telephones, chats and walks. The word `habits` in place of a name packs only them.
- `src/actor.rs` turns that into bone matrices and draws the body. `src/habit.rs` chooses who does what and when, `src/soles.rs` lets feet step instead of slide, `src/telephone.rs` holds what the hand reads.

The guards are in `security.nac`: two photographed officers whose marks are painted over, and hundreds of modelled parts with paint, scratches and dust of their own. All six ranks share two pictures of 8192 by 4096. `machines.nac` holds cameras, sentry guns and drones in the same format:

    blender -b --factory-startup --disable-autoexec -P tools/pack_guards.py -- [SOURCE] [--quick]
    blender -b --factory-startup --disable-autoexec -P tools/pack_machines.py -- [--quick]

- `tools/guard_shapes.py` and `tools/machine_shapes.py` say what is worn and what things are built of, `tools/guard_forms.py` has the plain bodies they are made from.
- `tools/guard_paint.py` has the paints: coated plates, steel, rubber, webbing, cloth.
- `src/squad.rs` and `src/machines.rs` read them, `src/beacon.rs` draws the halo of their lamps. Without these files the game falls back to `src/armor.rs` and `src/hall.rs`.

The full version takes 20 minutes for the guards and 5 for the machines, `--quick` a third of that with coarser shadows in the paint.

The player is built from parts of two of the same avatars plus our own armor, mask and coat. This writes `suit.nac` (the body), `suit_arms.nac` (finer arms for the first person, five fingers with three joints each), `null_clips.nac` (the body's clips) and `null_right.nac`, `null_left.nac` and `null_climb.nac` (the clips of the arms):

    blender -b --factory-startup --disable-autoexec -P tools/pack_player.py --

It takes the source directory and any of the names `body`, `arms`, `clips`, `right`, `left` and `climb` as arguments. Without these files the game draws a simpler player.

- `tools/pack_player.py` picks the clothes, dyes them and places plates, belt and light seams.
- `tools/player_shapes.py` makes plates, seams and the coat out of plain numbers.
- `tools/player_poses.py` holds the poses of the whole body.
- `tools/arm_right.py`, `tools/arm_left.py` and `tools/arm_climb.py` hold the poses seen through the player's eyes. `tools/hand_rig.py` bends the fingers and closes them around things, `tools/hand_view.py` draws hands without the game.
- `tools/arm_shape.py` gives those arms their folds, their cloth and their slimmer fingers.
- `src/poise.rs` tracks what the arms, hips and head are doing. `src/hero.rs` layers the clips, swings the coat and draws. `src/arms.rs` does that for the arms, with `src/arm_right.rs`, `src/arm_left.rs` and `src/arm_climb.rs` for one job each. `src/arsenal.rs` models the blade and the launcher.

`python3 tools/tour.py FOLDER hero hands` photographs the player in every act.

To add a person, give `actors.json` a model entry, repack it, and add it to `MODELS` and `role()` in `src/actor.rs`. Run the game with `--cast` to render every act to `cast<N>.rgba` (1280 by 720, bottom row first). `--benchmark --crowd` measures 25 people on screen.

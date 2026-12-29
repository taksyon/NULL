# Third playtest build, 2026-12-29

2560×1600, no visible window, one short run per row. Both builds were measured right after each other, so compare the rows with each other and not with the tables below. FULL and LOW follow the original camera path, ROOMS visits the interiors at FULL quality.

| GPU | Build | FULL FPS | LOW FPS | ROOMS FPS |
| --- | --- | ---: | ---: | ---: |
| RTX 5070 Laptop | third | 100.3 | 169.0 | 112.2 |
| RTX 5070 Laptop | second | 167.2 | 253.8 | 167.0 |
| Radeon 890M | third | 37.6 | 100.9 | 54.0 |
| Radeon 890M | second | 55.5 | 88.8 | 65.8 |

The third build adds shadows of people, reflections on floors, worn edges and a different exposure. On the 890M at FULL the largest part of the extra time is drawing the tower, about 4 ms per picture. Switching off single effects gave back 2.5 ms at most.

**Which card runs the game.** Started without further settings on this laptop, the game runs on the 890M. In a hidden window on the real desktop that gave 32 FPS at FULL, and 89 when asking for the RTX. `play.sh` therefore asks for the RTX. These two numbers were measured with timers built into the program, so they are a little low.

# Second playtest build, 2026-12-29

2560×1600, hidden window on native Wayland, one run with 240 frames per mode. FULL and LOW follow the original camera path, ROOMS visits the interiors at FULL quality.

| GPU | FULL FPS | FULL p95 ms | LOW FPS | ROOMS FPS |
| --- | ---: | ---: | ---: | ---: |
| RTX 5070 Laptop | 149.4 | 8.36 | 205.1 | 162.7 |
| Radeon 890M | 66.1 | 17.39 | 131.5 | 85.4 |

Before the back rooms, vending machines and hanging loads the same path ran at 158.2 and 70.8 FPS. Both cards stay above 60 FPS on average. The slowest frames of the 890M at FULL take a little longer than 1/60 s, so RESOLUTION or LOW is the better choice there. The market and Lethe House are not on the path. These numbers do not cover a visible window or its frame pacing.

# Patrol motion and shadow filtering, 2026-12-28

Build `01e999a551a2`, assets `73c1b86cd943`. Three hidden Wayland runs at 2560×1600 with 240 measured frames per mode. Each column reports the median of three runs. Times are milliseconds.

| GPU | FULL FPS | LOW FPS | FULL p95 | FULL median | NO_AO median | NO_SHADOWS median |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| RTX 5070 | 309.0 | 376.5 | 4.88 | 3.1 | 2.78 | 3.13 |
| 890M | 144.0 | 239.5 | 8.03 | 6.87 | 6.64 | 6.02 |

Run `nix-shell --run 'python3 benchmark.py --wayland --profile-passes'`. The extra modes disable one feature at a time. These differences estimate whole-frame impact and include clock and scheduling variation. They do not isolate GPU execution time. Directional shadows remain a larger cost than AO on the 890M. The RTX results vary between runs. Hidden rendering excludes interactive simulation and visible presentation.

# Wall Glitch, lighting and patrol rig, 2026-12-28

Build `57093dafafe4`, packed assets `73c1b86cd943`. Median of three native Wayland runs per GPU with indexed geometry, 2560×1600, 240 measured frames per preset. Hidden-window renderer timings exclude interactive gameplay and visible presentation.

| GPU | FULL FPS | FULL p95 ms | LOW FPS | LOW p95 ms |
| --- | ---: | ---: | ---: | ---: |
| RTX 5070 | 315.8 | 4.53 | 372.7 | 3.68 |
| 890M | 140.6 | 8.13 | 231.8 | 5.17 |

Compared with the indexed baseline below, FULL throughput fell 27% on RTX and 31% on Radeon. LOW fell 12% and 8%. These runs include all changes together. Measure individual pass timings next. Mean sampled RGB difference across GPUs was 0.184 / 255. All 18 Mesa offscreen comparisons passed on FULL and again with `--low --procedural`.

# Indexed meshes and equipment lighting, 2026-12-28

Build `51dee377be80`, packed asset digest `bf7b620ebf53`. Both runs use the new GGX lighting on imported equipment. Three alternating runs per geometry path on native Wayland, 2560×1600, 240 frames per preset. Table values are medians. Hidden-window rendering excludes gameplay simulation and visible presentation.

| GPU | Path | FULL FPS | FULL p95 ms | LOW FPS | LOW p95 ms |
| --- | --- | ---: | ---: | ---: | ---: |
| RTX 5070 | buffers | 432.8 | 2.6 | 423.9 | 3.04 |
| RTX 5070 | lists | 421.7 | 2.65 | 420.4 | 3.01 |
| 890M | buffers | 203.9 | 5.66 | 251.9 | 4.63 |
| 890M | lists | 198.3 | 5.69 | 257.4 | 4.65 |

The default buffer path improved FULL throughput by 2.6% on RTX and 2.8% on Radeon versus display lists. LOW changed by +0.8% and −2.1% respectively. These small changes may vary with power and thermal state. The prior wet asphalt build ran faster at FULL in a separate session. This comparison isolates the geometry switch within the current build.

Run `nix-shell --run 'python3 benchmark.py --wayland'` and repeat with `--legacy-geometry` after `--wayland`. Both record the geometry path in the history. The current indexed path produced a mean sampled difference of 0.198 / 255 between GPUs.

The [software geometry check](tools/check_geometry.py) compared 15 views in each of the full and procedural low presets. The largest frame mean difference was 0.000430 / 255. Individual rasterized edges differed by as much as 208 / 255, with at most ten color channels per frame differing by more than 16. [Equipment lighting comparison](screenshots/equipment-lighting.jpg) shows the previous lighting above the new version.

# Wet asphalt and sound update, 2026-12-28

Build `f5a10cd3fc01` embeds the sound effects. Packed visual asset digest `bf7b620ebf53`. These are the medians of three Wayland runs, each measuring 240 frames per preset at 2560×1600.

| GPU | FULL FPS | FULL p95 ms | LOW FPS | LOW p95 ms |
| --- | ---: | ---: | ---: | ---: |
| RTX 5070 | 439.4 | 2.6 | 441.7 | 2.66 |
| 890M | 221.3 | 5.12 | 283.1 | 4.2 |

Mean sampled RGB difference between the GPUs was 0.219 / 255. These hidden-window runs exclude audio, live simulation and visible presentation. Relative to the previous character pass, both Radeon presets improved, including LOW which skips the reflection pass. The measurements do not isolate the shader cost.

# Rendering checks, 2026-12-28

## The Spire, 28 December 2026

2560×1600, hidden window on native Wayland, 240 frames each. STREET is the FULL preset on the original camera path. ROOMS visits every interior viewpoint of the photo tour with all 63 characters present, at the same quality.

| GPU | STREET FPS | p95 ms | ROOMS FPS | p95 ms | LOW FPS |
| --- | ---: | ---: | ---: | ---: | ---: |
| RTX 5070 Laptop | 214 | 6.3 | 275 | 4.6 | 289 |
| Radeon 890M | 105 | 11.0 | 126 | 9.8 | 154 |

The street costs more than before (324 and 145 FPS on the last build of the approach alone): the tower, its people, glow and edge smoothing are now in the picture. Both cards stay above the 60 FPS target.

The rules, characters included, take 0.10 ms per step or 1.2 percent of one core (`cargo test --release -- --ignored speed --nocapture`). Baking the light takes 0.7 s at start-up on 24 threads. These numbers do not cover a visible window or its frame pacing.

## Character motion and leather

Build `dccf5ef375a5`, asset digest `bf7b620ebf53`. Medians from three hidden-window Wayland runs at 2560×1600 with 240 frames per preset. The benchmark tests rendering without live simulation or visible frame pacing. It does not measure the cost of playing the mission.

| GPU | FULL FPS | FULL p95 ms | LOW FPS | LOW p95 ms |
| --- | ---: | ---: | ---: | ---: |
| RTX 5070 | 402.5 | 2.81 | 460.7 | 2.38 |
| 890M | 173.5 | 7.4 | 232.0 | 5.07 |

The preceding single run measured 410.9 and 185.2 FPS at FULL on RTX and Radeon respectively. The new pass is slower in this sample. The runs do not isolate the cost of individual features. Rejecting offscreen characters preserved all 14 software capture frames byte for byte, with no clear throughput improvement in this scene. The mean sampled GPU image difference was 0.220 / 255.

# Rendering checks, 2026-12-27

The historical RTX run in bench.txt used a 611×715 drawable. It cannot establish a 2560×1600 baseline. The first sandboxed run exposed only llvmpipe. Later host runs verified both GPUs by OpenGL renderer and drawable dimensions.

## CC0 asset pipeline at 2560×1600

Build `57c84a931111`, packed asset digest `e35226d24057`. Medians from three native Wayland runs at 240 measured frames per preset. These are hidden-window rendering measurements, excluding live simulation and visible presentation.

| GPU | FULL FPS | FULL p95 ms | LOW FPS | LOW p95 ms |
| --- | ---: | ---: | ---: | ---: |
| RTX 5070 | 463.7 | 2.40 | 470.8 | 2.59 |
| Radeon 890M | 234.0 | 4.80 | 300.8 | 3.95 |

FULL throughput fell 8.3% on RTX and 18.9% on Radeon relative to the prior procedural build. Most of the change appeared in the material-only run `80951267ffb4` (467.5 and 241.9 FPS) before the props were added. The model pass `8a466764f221` measured 459.8 and 233.9 FPS. Drawing pavement after the walls gave little change. Both presets retain all 2K surfaces. The most promising next optimization is to reduce overlapping procedural and imported texture sampling, especially on the integrated GPU.

The mean sampled difference between the two GPU images was 0.218 out of 255 in each final run. [Equipment capture](screenshots/equipment.jpg) and [asset credits](assets/licenses/README.md).

## Materials and models at 2560×1600

Build `0ca062b897b7` on native Wayland, medians of three runs. Each run measured 240 frames per preset. These numbers cover scripted rendering in a hidden window. Visible gameplay also includes simulation, input and display pacing.

| GPU | FULL FPS | FULL p95 ms | LOW FPS | LOW p95 ms |
| --- | ---: | ---: | ---: | ---: |
| RTX 5070 | 505.7 | 2.13 | 542.5 | 2.23 |
| Radeon 890M | 288.5 | 4.01 | 400.2 | 2.88 |

The first weapon pass produced intermittent Radeon warnings at 245–267 FPS on FULL. Caching cargo geometry moved the next run to 284.4 FPS. Adding simulated interiors initially reduced RTX FULL to a median 330.1 FPS over three runs. Separating the glass shader from the reflection shader that discards fragments and drawing nearby towers first raised the next run to 513.4 FPS. All three final runs exceeded 500 FPS on the RTX. Mean sampled RGB difference between GPUs was 0.200 out of 255.

## Earlier Legion hardware baseline at 2560×1600

Build `eecdfed527fb` used 240 timed frames per preset. Wayland numbers are medians of five runs with that binary. X11 numbers are a single run of the same build. Each p95 entry measures frame time in milliseconds.

| Backend | GPU | FULL FPS | FULL p95 | LOW FPS | LOW p95 |
| --- | --- | ---: | ---: | ---: | ---: |
| wayland | RTX 5070 | 342.4 | 3.11 | 355.3 | 3.19 |
| wayland | 890M | 272.1 | 4.44 | 374.0 | 3.36 |
| x11 | RTX 5070 | 286.1 | 4.18 | 330.1 | 3.48 |
| x11 | 890M | 57.9 | 17.83 | 58.2 | 17.52 |

FULL is the current maximum quality. The RTX clears 60 FPS in this hidden-window renderer test. These results exclude gameplay simulation and visible compositor pacing. Native Wayland swap calls returned almost immediately. On an earlier build, omitting swaps on X11 raised Radeon FULL from 58.2 to 259.2 FPS. Presentation affects timing even though the swap call itself takes little time. Native Wayland is now preferred for the benchmark.

### Regression investigation

- Two X11 runs with turbine attributes mixed into static geometry yielded 114.1 and 114.4 FPS on RTX FULL. Separate rotor display lists restored 285.6 FPS. Resetting texture coordinates after each rotor pass prevented the next draw inheriting the rotation.
- Radeon Wayland showed depth artifacts on the facade. Requesting at least 24 depth bits reduced the sampled mean RGB difference from 5.43 to 0.152 out of 255. See [RTX capture](screenshots/RTX-5070.jpg) and [Radeon capture](screenshots/890M.jpg).
- Radeon Wayland timing warnings occurred with identical binaries. FULL ranged from 244.9 to 281.9 FPS and LOW from 351.5 to 381.5 FPS. Three repeats did not establish a sustained slowdown. Use repeated runs for comparisons.

## Software measurements at 2560×1600

These are short Mesa llvmpipe checks, 12 measured frames per mode. The raw history is in performance.jsonl. No hardware extrapolation is appropriate.

| Binary prefix | Change | FULL FPS | LOW FPS |
| --- | --- | ---: | ---: |
| c3b3a7802c6b | Fixed benchmark dimensions | 11.9 | 18.7 |
| c2a5fe2df879 | Skyline, rain and light spill | 11.9 | 18.2 |
| 172ec22ed1a1 | Cargo and guard attention | 11.9 | 18.6 |
| 1ef8df32a761 | Reuse texture storage | 12.0 | 18.1 |
| 9f98ebe09317 | Eight bloom samples | 13.0 | 18.4 |
| 187ad66a80c5 | Fixed simulation step and traversal | 13.1 | 17.9 |

LOW dipped in the last single run. Three additional pairs of runs with alternating order compared 172ec22ed1a1 to 187ad66a80c5. Median LOW stayed at 18.5 FPS for both builds. Median FULL rose from 11.8 to 13.2 FPS. Texture reuse produced identical comparison images. Cutting bloom taps from 16 to eight accounted for most of the observed FULL improvement. Hardware timing and moving-image inspection are still needed.

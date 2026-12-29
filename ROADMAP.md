# NULL rendering roadmap

The Spire is the reference level. Keep the Rust simulation and the existing NixOS and Wayland build playable at every step. Use the street, guard, equipment, and rooftop captures to judge changes. Keep the wet asphalt readable and preserve silhouette contrast during Glitch.

## Where things stand (29 December 2026)

The mission can be played from the street to the roof and back. The second playtest asked for more to climb, ducts as roads, a Glitch that looks like one, drop assassinations, a second jump, powers on the mouse, a visible body, a better grip on the blade and a picture closer to a photograph. All of that is in the third playtest build.

**Next, after the third playtest**

1. Whatever the playtest shows. Nothing new has been judged in motion or by ear yet.
2. Win back speed. The new light costs about a third of the frame rate, most of it for drawing the tower.
3. The two duct entrances that don't work, and more light in tunnels and pipes.
4. Smoother thin lines while moving (temporal antialiasing).
5. Blood that leaves stains, and hands that close around what they hold.
6. The market and Lethe House as part of the benchmark.

The section below describes the renderer before this work.

## Current build

Indexed OpenGL geometry covers buildings, rotors, props, characters, cargo and weapons. Dynamic markers and effects share a streaming buffer. The compatibility renderer still handles the HUD, rain lines, contact shadows and final screen quad directly. Use `--legacy-geometry` to compare display lists against the new path.

Equipment, architecture, weapons and armor share GGX lighting. FULL adds a single directional shadow map, a floating-point HDR scene, depth-based ambient occlusion and tone mapping. Ambient lighting and street reflections remain approximate. Regular guards use the first imported skin and walking clip for the lower body.

The clip now drives the torso and arm swing as well as the legs. The 2048² directional map uses hardware filtering. The benchmark can measure the effect of disabling shadows and ambient occlusion individually.

**Next work** is to check foot placement on ledges and stairs, blend patrol into alert and firing poses, then evaluate cached static shadow casters on Radeon before adding volumetric scattering.

## Order of work

| Priority | Work | Completion check |
| --- | --- | --- |
| 1 | GPU geometry and rendering architecture | Finish moving residual immediate draws into batches. Separate camera, materials and pass state from SDL input. Maintain a repeatable geometry comparison. |
| 2 | Physically based materials and lighting | Share the equipment lighting model across armor, weapons and architecture. Define lamp positions and intensity once. Preserve emissive trim, rough asphalt and cloth detail. |
| 3 | Dynamic shadow maps | Start with one light on the approach. Check moving guards, cargo and rotors for detached shadows, shimmer and self-shadow artifacts. |
| 4 | Screen-space ambient occlusion | Use scene depth and normals to shade contact areas. Check thin railings and silhouettes for halos. Keep a low-preset bypass. |
| 5 | HDR and tone mapping | Accumulate scene lighting in floating point, then apply exposure and one display transform before drawing the HUD. Check neon clipping and dark interior visibility. |
| 6 | Volumetric atmosphere | Integrate depth-aware scattering with shadowed lights. Check rain, dark corners and rooftop visibility. |
| 7 | Imported characters | Add a licensed skinned glTF reference asset and validate joint transforms, weights, texture sets and provenance before replacing the guard. |
| 8 | Animation and locomotion | Blend imported clips with the existing gait and foot placement. Verify crouch, jump, mantle, blade and launcher poses in both cameras. |
| 9 | Modular architecture | Detail one navigable street-to-rooftop route first. Test collision, cover, alternate access and Glitch previews before expanding. |
| 10 | Optional hardware ray tracing | Evaluate backend and device support after the raster baseline is stable. Keep this optional and measure image quality and frame cost against the raster path. |

## Validation

Run release tests and the scripted mission, compare deterministic captures, then inspect the affected views. Benchmark each GPU on native Wayland. Record frame times and p95 alongside the build and packed asset digests in [PERFORMANCE.md](PERFORMANCE.md). Validate new external files against their recorded checksums and retain redistribution terms.

# Placed sound, living water and a faster headset

The game moves to Relic with Waves 31 to 41. The 140 named pictures at final light are the same as
before, and baked light stays valid.

### Changed

- **Sound (`src/audio/space.rs`):** sounds that have a place reach each ear with its own delay and
  loudness, walls dampen them, and every room has its own echo. Music, ambience and the narrator are
  as they were. Scripted runs replay as before.
- **Cistern boats (`src/zones/cistern/swell.rs`):** they float on Relic's shallow-water field, rock
  when the water is stirred and lie still within some ten seconds. Calm water costs nothing.
- **Wading (`src/game/wade.rs`):** every step stirs shallow water, and its reflections sway; not on a headset.
- **Quest 3:** whale hall `27 -> 38 fps`, greenhouse `37 -> 40 fps` (its cap), depot
  `19.5 -> 15.8 ms` and cistern `18.2 -> 16.6 ms` of GPU time.
- **Mac (`--pace --bake final`):** hillside slides `9.2 -> 7.2 ms`, tram `10.1 -> 7.6 ms`, greenhouse
  `8.9 -> 8.0 ms`; no scene is slower beyond the difference between two runs.
- **Bake cache (`src/bake/cache.rs`):** settings the engine has gained since no longer change the
  key, so an engine update does not bake everything again.
- **Meshes of the rides (`src/links/meshkit.rs`):** the memory of merged vertices is given back, which brings the
  park under its 640 MiB again (`main` was 0.3 MiB over, and its test failed).

### Tried and left out

- **TSR** in place of TAA upscaling: about 6 % more detail for 8 to 15 % more time per frame at Low.
- **SDF reflections** in the cinema: the gilding catches the light, but a frame takes 5.3 ms instead
  of 3.0, whatever the number of steps. In the greenhouse they are barely seen.
- **Global SDF** shadows and occlusion: they crush the dark corners.
- **WBOIT, bindless draws, pipeline cache:** the same pictures, and no time saved.

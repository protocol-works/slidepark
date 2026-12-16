# Sources for `assets/links`

Every file here was generated for this project; nothing was downloaded.

- `sky.jpg`, `ground_forest_*`, `ground_meadow_*`, `bark_*`, `plastic_grime_*`,
  `tree_{beech,oak,spruce,birch}_albedo.png`, `shrub_albedo.png`, `ivy_albedo.png`: generated with
  an image model, then tiled, keyed to alpha and given derived height and roughness maps by
  `tools/process.py`.
- Everything else: drawn by `tools/procedural.py` (`python3 assets/links/tools/procedural.py
  assets/links [names]`).
- `hill_sky.jpg`: golden-hour panoramic sky dome upgraded for this project with an image model
  (Nano Banana) over the original `tools/hill_sky.py` layout, resized to 2048x512 and blended for
  seamless 360-degree horizontal wrapping.
- `tram_*`: the tram car's timber, paint, brass, leather, glass and its enamel adverts (all the
  brands are invented), drawn by `tools/tram_textures.py`
  (`python3 assets/links/tools/tram_textures.py assets/links [names]`).
- `hill_glazing_*`, `hill_stains_*`, `hill_sleeper_*`, `hill_sign_*`: greenhouse glazing, the
  weather on the buildings' walls, old sleepers and the cinema's blade sign, drawn by
  `tools/hill_textures.py`.
- `hill_spray_albedo.png`: leafy branch ends cut from `shrub_albedo.png` by `tools/hill_textures.py spray`.
- `hill_seedgrass_albedo.png`, `hill_umbel_albedo.png`, `hill_board_albedo.jpg`: drawn by `tools/hill_textures.py` (`seedgrass`, `umbel`, `board`); the notice board's park name is invented.
- `veg_canopy.jpg`: seamless top-down mixed woodland canopy texture generated for this project with
  an image model (Nano Banana) and edge-blended for four-way tiling.
- `veg_bark_albedo.jpg`, `veg_bark_height.jpg`: 3-column tree bark atlas (European oak, paper
  birch, Scots pine) upgraded for this project with an image model (Nano Banana), sliced to exact
  512x1024 vertically seamless strips, with a matching high-pass height map derived from luminance.
- Other `veg_*`, `hill_gravel_*`: the hillside's vegetation and paths (leaf sprays, boughs and bark of
  each tree, meadow plants, whole distant trees, closed canopy from above,
  path gravel), drawn leaf by leaf by `tools/veg_textures.py`
  (`python3 assets/links/tools/veg_textures.py assets/links [names]`).
- `ext_*`: the building exteriors' textures, drawn by `tools/ext_textures.py`
  (`python3 assets/links/tools/ext_textures.py assets/links [glazing stains dome atlas]`):
  `ext_glazing_albedo.png` (glasshouse and depot glazing; alpha is how much a pane hides, none
  where one has fallen out), `ext_stains_albedo.png` (weather on the walls), `ext_dome_*`
  (the observatory's riveted copper dome) and `ext_atlas_albedo.png` (signs, doors, windows,
  posters and decals for all four buildings in one sheet; every name and title on it is
  invented).

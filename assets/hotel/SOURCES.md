# Hotel assets

Every file in this folder was made for this project; nothing is third-party.

- `wallpaper_albedo.jpg`, `carpet_albedo.jpg`: generated with an image model, then cropped to whole
  repeats of their pattern and resampled.
- `wallpaper-old_albedo.jpg`, `carpet-old_albedo.jpg`: the same two aged by a script: yellowed, stained and
  worn, the wallpaper torn to the plaster of `assets/cinema/concrete_albedo.jpg`.
- `bark_*`, `marble_*`, `checker_*`, `parquet_*`: albedo generated with an image model and made seamless;
  the `_height` and `_roughness` maps are derived from the albedo.
- `ticking_albedo.jpg`: procedural.
- `fans_*`, `fans-old_*`, `stripe_*`, `stripe-old_*`, `tile_*`, `tile-old_*`, `panel_*`, `panel-old_*`,
  `canvas_albedo.jpg`: the finishes of the bar, the bedroom, the bathroom, the ballroom and the film
  flats, drawn by a script; the `-old` ones aged by it.
- `globe_albedo.jpg`: an invented world, drawn by a script from noise.
- `signs_albedo.jpg`: number plates, door signs, the lever plates, the maker's card of the piano, its
  sheet music (random notes), the dial of the safe and the picture on the label of the pot, drawn by
  a script with the Inter typeface in `assets/hud/` (see `assets/hud/SOURCES.md`).
- `husk_albedo.jpg`, `husk_height.jpg`, `leaf_albedo.jpg`: the coir of a coconut, strand by strand, and
  the leaflet of a palm, drawn by a script from noise.
- `lacquer_albedo.jpg`, `lacquer_height.jpg`, `lacquer_roughness.jpg`, `lacquer_ao.jpg`: red lacquer that has cracked and come off the wood, drawn by a script from noise, with roughness/AO derived by a wrap-safe Python PBR script.
- `stencil.png`: the numbers and words painted on the flats and the floor, drawn by the same script.
- Companion `_height`, `_roughness`, and `_ao` PBR maps (512 px) and wrap-safe micro-contrast enhancements across `marble`, `checker`, `parquet`, `bark`, `fans`/`fans-old`, `panel`/`panel-old`, `tile`/`tile-old`, `stripe`/`stripe-old`, `wallpaper`/`wallpaper-old`, `carpet`/`carpet-old`, `ticking`, `canvas`, and `signs`: generated procedurally for this project with Python/PIL/numpy/scipy preserving exact UV and pattern alignment.

The room also uses textures of the cinema and the greenhouse, listed in their own folders.

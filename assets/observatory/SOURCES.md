# Observatory assets

Every file in this folder was made for this project; nothing is third-party. Only the files
below have their sources recorded so far.

- `ashlar_albedo.jpg`: weathered Victorian ashlar stone albedo edited for this project with an
  image model (Nano Banana) over the original block layout to add damp-stone weathering and crevice
  moss while preserving normal-map alignment; seamlessly edge-blended.
- `ashlar_height.jpg`, `flags_height.jpg`, `floorwet_height.jpg`, `floordrip_height.jpg`: height
  maps for parallax occlusion, derived from the matching `_normal.jpg` by
  `scripts/height-from-normal.py <name>_normal.jpg <name>_height.jpg --half` (default
  high-pass of 1/24 of the tile): the normals' slopes are integrated over the tile in the
  frequency domain, the broad swell is removed, the result is stretched between its 1st and 99th
  percentiles and halved. The game resamples them to the normal maps' size when it loads.
- `paint_new.png`: the signs of `paint.png` as they were when the paint was new, for what the goggles
  show. Drawn by `tools/fresh_paint.py`, which places everything where `paint.png` has it; lettered in
  the operating system's DIN Condensed Bold, of which nothing but the drawn letters is kept.
- `sheets.jpg`: upscaled to 2048x2048 with sharpened star chart & telescope elevation engraving,
  and replaced the meridian log, astronomical letter, Cygnus-Lyra star plot, and blank parchment
  regions in-place (preserving exact atlas UV bounds) using laid rag-paper texture, foxing, and
  system serif/script fonts (`Baskerville`, `Copperplate`, `Georgia Italic`, `Snell Roundhand`).
- `books.jpg`: upscaled to 2048x2048 preserving exact spine column boundaries (`SPINES`), with
  sharpened gilt-tooled leather spines, astronomy spine titles, striated aged page edges, and
  pebbled leather / Victorian marbled-paper cover boards.
- `brass_albedo.jpg`, `brass_roughness.jpg`: seamlessly tiled hand-rubbed antique brass patina
  with oxidized bronze tarnish blooms, lathe-brushed wear, subtle crevice verdigris specks, and
  paired roughness variation aligned with `brass_normal.jpg`.
- `dome_albedo.jpg`, `domea_albedo.jpg`, `domeb_albedo.jpg`: enhanced weathered slate-grey paint
  patina, burnt-sienna rust depth, and vertical rain-streak oxidation preserving exact normal-map
  alignment and seamless edges.

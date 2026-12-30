# Sources for `assets/links`

Every file here was generated for this project; nothing was downloaded.

- `sky.jpg`, `ground_forest_*`, `ground_meadow_*`, `bark_*`, `plastic_grime_*`,
  `tree_{beech,oak,spruce,birch}_albedo.png`, `shrub_albedo.png`, `ivy_albedo.png`: generated with
  an image model, then tiled, keyed to alpha and given derived height and roughness maps by
  `tools/process.py`.
- Everything else: drawn by `tools/procedural.py` (`python3 assets/links/tools/procedural.py
  assets/links [names]`).
- `hill_sky.jpg`: golden-hour panoramic sky dome upgraded for this project with an image model
  (Nano Banana) over the original `tools/hill_sky.py` layout, resized to 2048x512 and C1 cosine-
  feathered across the 360-degree horizontal wrap boundary for an invisible seam.
- `tube_rim_albedo.png`: moss and weathered olive-rust seepage rim overlay derived from
  `tools/tube_textures.py` with pale streaks toned down to organic water-seepage stains.
- `roof_rust_albedo.jpg`, `roof_rust_roughness.jpg`: weathered galvanized corrugated iron roof
  sheet upgraded from `tools/procedural.py` via multi-scale PIL/numpy PBR compositing aligned with
  `roof_rust_height.jpg` (weathered silver-slate zinc, patchy iron-oxide rust blooms, vertical
  rainwater streaks, and olive moss in troughs, with matched zinc-vs-rust roughness).
- `stone_wall_albedo.jpg`, `stucco_albedo.jpg`: observatory weathered mossy ashlar masonry and
  cinema weathered 1930s warm cream-apricot Art Deco plaster upgraded from `tools/procedural.py`
  via height-aligned PIL/numpy weathering (crevice moss, vertical rain streaks, porous grain).
- `tube_wall_{teal,coral}_{worn,derelict}_albedo.jpg`: translucent fiberglass slide wall patina
  enriched from `tools/tube_textures.py` with deeper sun-bleached gelcoat saturation, waterline
  mineral rings, and subtle fiberglass roving micro-grain preserving exact UV and rivet layout.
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
- `beach_sand_*`, `beach_canvas_albedo.jpg`: generated with an image model, then made seamless (the
  canvas cut to one repeat of its stripes); the sand's height map is derived from its picture.
- `beach_notice_albedo.jpg`: drawn by script with the project's own font; the wording is invented.
- `baths_clock_albedo.jpg`: the face of the clock in the swimming bath on the way to the Deep End,
  drawn by `tools/baths_clock.py` with the project's own font; the maker's name is invented.
- The three rides into the rooms also use pictures of the rooms they lead to, which are recorded
  there: `assets/cistern/`, `assets/deep-end/`, `assets/hall/` and `assets/whale/`.
- `tube_wall_yellow_*`: the coral walls recoloured by script to the gelcoat of the rides under the
  hill, keeping their chalk, stains and moss.
- `first_kelp.webp`: three blades of kelp generated with an image model, then cut out by script
  into one sheet with alpha.
- `first_whale_albedo.jpg` and `first_skin_height.jpg`: the whale of the first ride, of the passage to
  Phase Two and of the last look in the greenhouse. Both are painted by `tools/whale_skin.py` over
  the layout of her body in `src/links/whale/`: slate back, marbled belly, lips, callosities, the
  scars of a propeller and the marks of teeth. The height map holds three grey pictures: in red a
  close-up of whale skin that tiles, generated with an image model and evened out by script, in
  green the relief of all of her, in blue flakes of old skin that tile.
- `return_sheeting_height.jpg`: folded reinforced polythene generated with an image model, evened out
  by script and made a height map.
- `ride_drowned_*`, `ride_iron_*` and `ride_boards_*`: what the tubes of the second lap are made of
  away from the hall: gelcoat with barnacles and weed, pitted iron with old green paint on it, and
  scaffold boards. Each is one picture generated with an image model, evened out and made seamless
  by script (`tools/ride_calm.py` then keeps the growth and the rust to patches); the height and
  roughness maps are derived from it. Enhanced via wrap-safe multi-scale PIL/numpy PBR compositing
  for crisp paint-flake/rust bevels, barnacle calcareous micro-relief, anisotropic wood grain, and
  matched wet-vs-matte roughness contrast while preserving exact UV and height alignment.
- `ride_glazed_*`: white glazed tiles with crazing, chips and dirt in the joints, drawn by
  `tools/ride_glazed.py`, enhanced via wrap-safe PIL/numpy glaze crazing, grout mineral weathering,
  and ceramic-vs-mortar roughness separation.
- `tube_wall_yellow_*`, `first_whale_albedo.jpg`, `first_skin_height.jpg`, `beach_canvas_albedo.jpg`,
  `baths_clock_albedo.jpg`, `office_{vinyl,laminate,wool,steel}_albedo.webp`: Lap 2 ride and whale
  textures enhanced via PIL/numpy micro-detail compositing (fiberglass roving weave, epidermal skin
  micro-contrast, 1024 px woven canvas twill, 1024 px enamel clock dial sharpening, and 1024 px
  office linoleum/laminate/wool/enamel finishes) with exact mean-albedo and UV preservation.
- `ride_numbers.png`: the digits 1 to 9 as stencils, as the distance to their edge, drawn by
  `tools/ride_numbers.py` with the project's own font.
- `ride_maker.webp`: the cast plate of the iron lengths as a height map, drawn by
  `tools/ride_maker.py` with the project's own font; maker and wording are invented.
- `office_{vinyl,steel,laminate,wool}_*`: what the office on the way round is made of: worn vinyl
  tiles, stove enamel, desk tops and the chair's cover. Each is one picture generated with an image
  model, evened out and made seamless by script; the height maps are derived from it.
- `office_sheet.webp`, `office_wear.webp`: everything in that office with ink or a colour of its own
  (year planner, signs, notices, key board, towel, papers, keys of the machines), and the dirt on
  its floor, drawn by `tools/office_sheet.py` with the project's own font; all wording is invented.
- `office_light_{a,b,c}.webp`, `office_light.bin`: the light of that office each time round, traced
  from the room itself by the test `trace_the_light` in
  `src/links/under/returns/office/light/tests.rs` and packed by `tools/office_light.py`. Trace it
  again after any change to the room.
- `reel_*`: what the film rides of the third lap are made of. Nothing on them is taken from a film.
  - `reel_{pier,hotel}.jpg` (the pictures that play in the beams), `reel_street.jpg` (house
    fronts at night), `reel_backdrop.jpg` (the painted evening sky), `reel_runner.jpg` and
    `reel_door.jpg` (carpet and door of the corridor), `reel_ply_albedo.jpg`,
    `reel_{cobbles,sponge,flock,wallpaper,wainscot}_albedo.jpg`: generated for this project with an
    image model, then cropped; those that tile were evened out and made seamless by script. The
    height maps of the cobbles and the sponge are derived from their pictures.
  - `reel_miniature.jpg` (the frame that jams and burns): the game's own model valley, a capture of
    the room `miniature` once it is all in colour, straightened, cropped and a little brighter.
  - `reel_luggage.jpg` (the labels on the suitcase and the plate of the trolley): drawn by
    `tools/reel_luggage.py` with the project's own font (every hotel on it is invented), then
    enhanced via region-preserving PIL/numpy leather pebble grain, label micro-contrast and
    brushed-brass plate grain.
  - `reel_{runner,door,wainscot_albedo,wallpaper_albedo,sponge_albedo,flock_albedo,ply_albedo}.jpg`
    and `reel_diver.jpg`: enhanced via wrap-safe / cell-isolated PIL/numpy micro-detail, weave
    grain, and 1936 silver-halide tonal contrast preserving exact tiling and atlas alignment.
  - `reel_cut_{pier,hotel,miniature}.jpg` with `reel_cut_*_cut.png` (the scenery that stands in the
    beams) and `reel_hands.jpg` with `reel_hands_cut.png` (the model maker's gloves and his tree):
    pictures of single things before a plain magenta ground, generated for this project with an image
    model; cut out and packed into atlases by script, the `_cut` files being their outlines.
  - `reel_diver.jpg` (the frames of the film strip: somebody dives from a tower) and
    `reel_numbers.png` (the digits on the doors): drawn by `tools/reels.py`, the first over a picture
    of an empty lido generated with an image model, the second with the project's own font.
  - `reel_brush.jpg`: strokes of a brush as a height map, drawn by `tools/reel_brush.py`.

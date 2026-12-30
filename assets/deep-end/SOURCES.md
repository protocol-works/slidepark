# Deep End assets

Every file in this folder was made for this project; nothing is third-party.

- `wall_*`, `walln_albedo.jpg`, `deck_*`, `deckn_albedo.jpg`, `pool_*`, `dado_*`, `trim_*`: tile sets.
  Pictures of tiled surfaces were generated with an image model; a script cut single tiles out of them,
  shuffled them into larger seamless panels and worked out the `_height`, `_normal` and `_roughness` maps
  with sunken grout and every tile a little out of true. `walln` and `deckn` are the same panels clean, as
  they were in 1988.
- `bed_albedo.webp`, `brick_albedo.webp`: what is behind the missing tiles: ridges of adhesive on render,
  and bare brick, with their height in alpha. Made seamless by a script from three pictures (bricks,
  adhesive, render) generated with an image model.
- `grime_albedo.webp`: runs of lime and rust and a crust, cut out of two pictures generated with an image
  model on a black ground and keyed to alpha.
- `stain_albedo.webp`: four wide water stains with runs and a tide line, drawn by a script from noise.
- `gelcoat_albedo.jpg`: the project's own `assets/links/tube_wall_teal_worn_albedo.jpg`, recoloured yellow
  by a script (see `assets/links/SOURCES.md`).
- `signs_albedo.jpg`, `signs_roughness.jpg`: enamel plates, boards and valve dials, drawn by a script and
  set in Inter (`assets/hud/InterVariable.ttf`, SIL Open Font License 1.1). The depth plates are pale on navy,
  which can be read in full sun, where thin dark figures cannot.
- `names_albedo.jpg`, `names_height.jpg`, `names_roughness.jpg`: SHALLOW END and DEEP END as small tiles,
  drawn by a script from the same typeface.
- `swan_albedo.jpg`, `swan_roughness.jpg`: the swan boat's white gelcoat with its crazing, scuffs, tide
  line, runs and chips, drawn by a script from noise.
- `mosaic_albedo.webp`: a duck and her three young in small stones on waves, 128 by 64 of them, drawn by a
  script; below it the same picture as it is today, with the ducks gone and some other stones with them.
- `things_albedo.webp`: the skins of what lies and floats about today (balls, rings, ducks, the pull buoy,
  the torpedo buoy, the flipper, air bed, lane floats, the label of the bottle) as patches of one sheet,
  with the clean skin and the paint of a new duck beside them, painted by a script from noise.
  Lettering in Inter (as above) and IBM Plex Mono (`assets/hud/IBMPlexMono-Medium.ttf`), both SIL Open
  Font License 1.1.
- `foam_albedo.webp`: the two swimming boards of foam, faded and rubbed pale at the rim, drawn by a script
  from noise. Lettering in Inter (as above).
- `bill_albedo.jpg`: the bill of the gala and the day's board, drawn by a script and set in the same typeface.

The dirt, the missing tiles, the moving light, the cracked pane and the wet basin are worked out in
shaders (`src/zones/deep_end/*.wgsl`) and need no pictures of their own.

In-place procedural PBR refinement (ceramic glaze crazing, Majolica dado edge glaze pooling, unglazed
deck terrazzo mineral grain, bevel normal sharpening, vitreous enamel roughness contrast, and fiberglass
gelcoat micro-detail on `wall_*`, `dado_*`, `deck_*`, `pool_*`, `trim_*`, `swan_*`, and `signs_*`) was
generated deterministically in Python/NumPy/Pillow while preserving exact tile grids, signage layout,
and toroidal seamlessness.

The zone also uses `tube_paint_*` and `tube_wall_worn_roughness.jpg` from `assets/links/`, and
`hull_albedo.jpg`, `hull_height.jpg` and `hull_roughness.jpg` from `assets/cistern/` for the planks of the
boat. The plant room is built of `white_*` from `assets/cistern/` and `screed_*`, `formed_*` and `block_*`
from `assets/whale/` (see the `SOURCES.md` of each folder).

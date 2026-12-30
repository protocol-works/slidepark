# Whale assets

Every file in this folder was made for this project; nothing is third-party.

- `block_*`, `boards_*`, `card_*`, `formed_*`, `glulam_*`, `ply_*`, `rock_*`, `sawn_*`, `screed_*`:
  the albedo is a picture from an image model, made seamless; the `_height` and `_roughness` maps
  are worked out from it. The blocks are laid out in their bond from pictures of single block
  faces.
- `plank_*`: one board out of `sawn_*`, mirrored so that it repeats without a joint.
- `gelcoat_*`, `gelnew_albedo.jpg`: the whale's paint, worn and new, drawn by
  `tools/paint_whale.py` over a picture of weathered gelcoat from an image model.
- `baleen_albedo.jpg`, `baleen_normal.png`: the plates in its mouth, drawn by the same script.
- `sand_*`, `sheet_*`: sand and dust-sheet cloth, pictures from an image model, made seamless, with
  height and roughness worked out from them.
- `keyed_*`, `skim_*`: the first coat of render, scratched crosswise for the next one to hold, and the
  plaster over it, made in the same way from pictures of the same kind.
- `precast_*`: the face of the precast planks of the retaining wall, made in the same way.
- `foil_*`: taped insulation boards with foil on them, a picture from an image model; its light is
  evened out and its relief worked out by `tools/paint_foil.py`.
- `mural.webp`: the mural as far as it was set out: chalk grid, string, the first strokes and the
  painter's notes, drawn by `tools/paint_mural.py` with the project's own copies of open fonts.
- `wear.webp`, `marks.webp`: dust and damp on the floor, tracks, chalk words and the hooter's
  lettering, drawn by `tools/paint_floor.py` with the project's own copies of open fonts. The lower
  half of `marks.webp` is what the last week of building left: joints, the line where water stood,
  rust, stencils, chalk and level marks, boots in the screed. It is drawn by `tools/paint_wear.py`
  with the same fonts, which comes after the other.
- `damp.webp`: six stains and two strips of rising damp for the walls, cut out of a picture from an
  image model by the same script. The third below them is somebody's tally of the whale's laps in
  chalk, drawn by `tools/paint_site.py`, which comes after it.
- `leaves.webp`, `opening.jpg`, `drum.jpg`: what the opening in 1988 was to have (leaves and
  flowers, tubs of ice cream, the price board, the whale's roundel, straw, the mural) and the paint
  of the mixer's drum. Pictures from an image model, cut out and arranged by
  `tools/paint_opening.py`, which also draws the words with the project's own copies of open fonts.
- `frieze.webp`: the fish, weed, gulls and boats painted on the walls in 1988. Two sheets of motifs from
  an image model, cut out and packed by `tools/paint_sunday.py`, which prints where each one lies.
- `gloss.webp`, `gloss_normal.jpg`, `sunday.jpg`, `wet.webp`: the sea they swim in and the marks the
  brush left in it; signs, prices, papers and packets of that Sunday; wet feet. All drawn by the
  same script, words and all, with the project's own copies of open fonts. The makes are made up.
- `film.webp`, `film_height.jpg`, `webbing.jpg`, `stickers.webp`, `eye.jpg`: the whale's wrapping and its eye, drawn by
  `tools/paint_wrap.py`; the folds of the film come from a picture of crumpled film from an image
  model.
- `pipe.webp`: what is sprayed, stuck and scratched on a length of pipe, the same on all five, drawn
  by `tools/paint_pipe.py` with the project's own copies of open fonts.
- `tins.webp`: five paint labels, the striped can of 1988 and the lids of both, drawn by
  `tools/paint_tins.py` with the same fonts. The makes of paint are made up.
- `netting.webp`, `drawings.jpg`, `signs.jpg`: drawn by `tools/paint_site.py`, words and
  all, with the project's own copies of open fonts in `assets/shared/fonts/`; the folds of the netting come from a picture from an
  image model.
- `grime_*`: downsized copies of `assets/links/plastic_grime_*` (see `assets/links/SOURCES.md`).
- `rust_*`: downsized copies of `assets/observatory/rust_*` (see `assets/observatory/SOURCES.md`).
- `pooltile_*`, `sky.jpg`: downsized copies of the same pictures in
  `assets/greenhouse/` (see `assets/greenhouse/SOURCES.md`).
- What `opening.jpg`, `signs.jpg` and `drawings.jpg` say about calling the whale is drawn over them
  by `tools/paint_calls.py`, to be run after `tools/paint_opening.py` and `tools/paint_site.py`.
- `block_*`, `screed_*`, `formed_*`, `glulam_*`, `boards_*`, `sawn_*`, `plank_*`, `rock_*`,
  `pooltile_*`, `sand_*`, and `drum.jpg` were further refined in-place with periodic-boundary
  cavity AO, micro-contrast, and physically calibrated roughness separation while preserving exact
  resolutions, seamless tiling, and UV alignment.

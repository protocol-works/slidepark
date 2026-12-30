# Landing Hall assets

Every file in this folder was made for this project; nothing is third-party.

- `shutter_*.jpg`, `slab_*.jpg`, `gelcoat_*.jpg`, `paintwall_*.jpg`: albedo generated with an image
  model, flattened and made seamless. The `_height` and `_roughness` maps are derived from it.
- `ceiling_albedo.jpg`, `ceiling_height.jpg`, `ceilingthen_albedo.jpg`: sixteen ceiling tiles
  composed from one generated picture of a tile, with procedural water stains, peeling and dirt.
  `src/zones/hall/bars.rs` draws the bars of the grid over them when the hall loads.
- `trough_albedo.jpg`, `trough_height.jpg`, `trough_roughness.jpg`, `casing_albedo.jpg`: worn white
  gelcoat, the inside and the outside of a slide: pictures generated with an image model, flattened,
  made seamless and laid side by side, with procedural scratches along the run. The height and the
  roughness are derived from them. `src/zones/hall/skins.rs` dyes them when the hall loads.
- `troughthen_albedo.jpg`: the generated gelcoat with a light procedural sheen, as new.
- `floorthen_albedo.jpg`, `floorthen_height.jpg`: a mosaic floor as new, procedural.
- `wallthen_height.jpg`: gloss paint with brush marks: `paintwall_height.jpg` under procedural
  strokes.
- `fibre_albedo.jpg`: bare glass fibre mat under resin, procedural.
- `litter_albedo.jpg`, `litter_height.jpg`, `lime_albedo.jpg`, `lime_height.jpg`: a drift of dead
  leaves and a crust of lime: pictures generated with an image model, flattened and made seamless.
  The height is derived from them.
- `panes.jpg`: frosted wired glass with weeds growing against it, a picture generated with an image
  model, reduced to grey. `src/zones/hall/panes.rs` draws the sky and the sun through it.
- `drawing.png`: what children drew on one of the slides with a marker, procedural.
- `counter.jpg`: the ten figures of the visitor counter and its plate, drawn with the same typeface
  as `signs.jpg` and worn procedurally.
- `signs.jpg`: number plates, number cards, boards and banner, drawn for this project with the
  Inter typeface (`assets/hud/InterVariable.ttf`, SIL Open Font License 1.1; see
  `assets/hud/SOURCES.md`) and worn procedurally.
- `decals.png`: one set of drips keyed out of a generated picture; the other stains, damp patches,
  rust runs, chalk strokes, plate ghosts and dust are procedural.
- `hatch.png`: a worn keep-clear box, procedural.
- `lost.jpg`: the lost property sign, note and key tag and the poster beside the arriving tube,
  drawn and worn like `signs.jpg`, with the same typeface.
- `cloth.jpg`: the bands of a swimming ring and four towels, procedural.
- `pooltile_*.jpg`, `rust_*.jpg`, `wood_*.jpg`: downsized copies of the project's own textures in
  `assets/greenhouse/`, `assets/depot/` and `assets/cinema/`.
- PBR fidelity pass (procedural, seeded deterministic numpy/PIL): `shutter_*`, `slab_*`,
  `paintwall_*`, `casing_albedo.jpg` (1024 px), `trough_*` (1536×768 px), `pooltile_*` (1024 px),
  `floorthen_*` (1024 px), `lime_*` (1024 px), `fibre_albedo.jpg` (1024 px), `rust_*` (1024 px),
  `wood_*` (1024 px), `litter_*` (1024 px), `cloth.jpg` (PVC/terrycloth micro-weave), and
  `ceiling_height.jpg` enhanced with seamless periodic micro-relief, high-pass detail, and
  roughness dynamic range.

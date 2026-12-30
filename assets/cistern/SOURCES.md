# Cistern assets

Every file in this folder was made for this project; nothing is third-party.

- `brick_*.jpg`, `floor_*.jpg`: wet engineering brick in English bond and worn stone flags. The
  albedo was generated with an image model and evened out; the joints in `_height` and
  `_roughness` were found in the albedo and redrawn. A script then repeated the brick twice each
  way, drew the tones of single bricks together, gave every brick a little tone of its own and
  pointed the joints with a pale mortar.
- `age_*`: what the water has left on the brickwork (damp, salt, tide lines, lime runs, algae), as
  one skin with alpha over 18.9 m by 8.4 m. Drawn by a script with procedural noise, on the joints
  of `brick_height.jpg`.
- `iron_*.jpg`, `rust_albedo.webp`: painted cast iron, and a skin with alpha of the rust that gathers
  on its edges and runs down from its bolts. Drawn by a script with procedural noise.
- `stone_*.jpg`, `paint_*.jpg`, `timber_*.jpg`, `hull_*.jpg`, `white_*.jpg`: dressed stone, flaking
  boat paint, larch boards, crazed gloss paint and limewashed brick. Generated with an image model
  and made seamless; `_height` and `_roughness` are derived from the albedo. The boards' stripes
  were then softened by a script, in the colour and in the height.
- `notice_albedo.jpg`: the boatman's notice as it was in 1988, enamel with specks and pooled edges.
  Drawn by a script with Inter (`assets/shared/fonts/`, SIL Open Font License 1.1).
- `signsnow_*.jpg`, `signsthen_albedo.jpg`, `gaugenow_albedo.jpg`, `gaugethen_albedo.jpg`: drawn by
  a script with Inter (`assets/shared/fonts/`, SIL Open Font License 1.1). The worn versions are
  the same drawing bleached and chipped with procedural noise, the rust taken from an
  earlier version of this folder's iron.
- `tag_albedo.jpg`: the enamel tag that has come off its gauge. Cut from the two signs pictures by
  a script, then bleached and chipped with the same procedural noise.
- `loose.webp`: what lies on the rack to be thrown, an atlas: cork, rope, the enamel of the mug and
  its chips, the decoy's paint, and the lifebelt with the boat's name. Drawn by
  `tools/paint_loose.py` with procedural noise and Inter (`assets/shared/fonts/`, SIL Open Font
  License 1.1).
- `tools/enhance_pbr.py`: deterministic Python/PIL/numpy PBR enhancement pass upgrading
  `floor_*` to 2048x2048 (damp silty mortar, mineral grain, wet-puddle roughness breakup),
  `stone_*`, `timber_*`, and `hull_*` to 1024x1024 with fine micro-relief, `iron_*` to rich dark
  Victorian cast-iron patina with peened height and oiled/rust roughness contrast,
  `brick_roughness.jpg` mortar/brick specular separation, and `age_albedo.webp` mineral crust
  crispness.

The slide tubes and the bare metal use `plastic_grime` and `rust_steel` from `assets/links/`.

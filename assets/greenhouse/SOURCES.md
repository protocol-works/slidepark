# Greenhouse assets

Every file in this folder was made for this project; nothing is third-party.

- `*_albedo.jpg`, `fern.png`, `ivy.png`, `reed.png`: generated with an image model, then made
  seamless or keyed to alpha. The `_normal` and `_roughness` maps are derived from the albedo.
  `brick_albedo.jpg`, `brick_roughness.jpg`, `iron_albedo.jpg`, `iron_roughness.jpg`,
  `pooltile_albedo.jpg`, `pooltile_roughness.jpg`, and `fern.png` were further PBR-graded
  in-house (preserving exact normal-map alignment, 4-way seamless periodicity, and alpha
  silhouettes) to add damp mortar moss, mineral efflorescence, antique Victorian sage-green
  paint with rust runoff streaks, sunlit fern foliage variation, and glazed ceramic mosaic
  roughness contrast.
- `tree_oak.png`, `tree_beech.png`, `tree_birch.png`, `bush.png`, `tuft.png`, `flowers.png`,
  `sky.jpg`, `tube_coral_*.jpg`, `tube_teal_*.jpg`, `tube_height.jpg`: downsized copies (the tube walls also
  turned a quarter turn) of the project's own generated images in `assets/links/`
  (see `assets/links/SOURCES.md`).
- `pad.png`: photographic 2x2 water-lily pad albedo edited for this project with an image model
  (Nano Banana) over the original procedural silhouettes, with the original alpha mask reapplied
  and edge-dilated.
- `glass_clear.png`, `glass_frost.jpg`, `murk.png`, `tide.png`, `moss.png`, `duckweed.png`, `foam.png`,
  `debris.png`: procedural.

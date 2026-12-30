# Pier assets

Every file in this folder was made for this project; nothing is third-party.

- `boards`, `canvas`, `jetty`, `ply`, `rock`, `tower` and `waves` (`_albedo`, `_height`,
  `_roughness`): pictures generated with an image model from written descriptions, made to tile and
  turned into height and roughness maps with a script. `jetty` shows eight boards to a tile.
- `sky_albedo.jpg`: the painted night sky with the painted sea under it, generated the same way. Its
  horizon is at 0.775 of its height, and `src/zones/pier/sky.rs` and `sea.wgsl` count on that.
- `rag_albedo.png` and `rag_back.png`: what is left of that sky today, its painted and its raw side,
  drawn from it and from `canvas` with a script (Pillow, NumPy): faded, stained and torn, with the
  tears in their alpha.
- `moon_albedo.jpg`: the moon of papier-mâché, generated the same way, with its corners filled.
- `painter_albedo.jpg`: what the sky painter left behind (the label, the notice, the two states of the
  easel's picture), composed with a script (Pillow) from the pictures above. The stencil capitals and
  the brush letters are no font: the script draws them out of plain shapes and strokes made for this.
- `thunder` (`_albedo`, `_height`, `_roughness`): dented, rusty sheet steel, computed from noise with a
  script (NumPy, Pillow) and lettered with the same stencil and brush.
- Wrap-safe PBR micro-detail, height relief, and monochrome roughness separation across `boards`,
  `canvas`, `jetty`, `ply`, `rock`, `thunder`, `tower`, and `waves` were refined in-house with a
  deterministic NumPy/Pillow FFT-periodic script.

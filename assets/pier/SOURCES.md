# Pier assets

Every file in this folder was made for this project; nothing is third-party.

- `boards`, `canvas`, `jetty`, `ply`, `rock`, `tower` and `waves` (`_albedo`, `_height`,
  `_roughness`): pictures generated with an image model from written descriptions, made to tile and
  turned into height and roughness maps with a script. `jetty` shows eight boards to a tile.
- `sky_albedo.jpg`: the painted night sky with the painted sea under it, generated the same way. Its
  horizon is at 0.775 of its height, and `src/zones/pier/sky.rs` and `sea.wgsl` count on that.
- `rag_albedo.png`: what is left of that sky today, drawn from it with a script (Pillow): faded,
  stained and torn, with holes in its alpha.
- `moon_albedo.jpg`: the moon of papier-mâché, generated the same way, with its corners filled.

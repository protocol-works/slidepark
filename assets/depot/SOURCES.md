# Depot assets

Every file in this folder was made for this project; nothing is third-party.

- `liveryrun_albedo.jpg`: working tram #14 weathered crimson-and-cream enamel livery edited for
  this project with an image model (Nano Banana) over the original band and lettering layout,
  tone-matched and horizontally edge-blended.
- `switchboard_albedo.jpg`: the voltmeter's dial, the enamel plate, the labels and the wrapper of
  the traction fuse, drawn for this project with a script (Pillow) and set in Inter SemiBold
  (`assets/shared/fonts/`, SIL Open Font License).
- `late_albedo.jpg`: the signs, tags, labels, papers, poster, painted sky, curtain and enamel of the last lap,
  drawn for this project with a script (`tools/paint_late.py`, NumPy and Pillow, fixed seeds) and set in
  Inter SemiBold (as above). Run it with `python3 assets/depot/tools/paint_late.py assets`. The four
  portraits on it (`tools/guests88.png`) are pictures of this game's own guests.
- `photos88_albedo.png` and `office88_albedo.jpg`: the strips of the photo booth, the spines of the
  ledgers, the face of the clock and a cork board, drawn for this project with a script
  (`tools/paint_photos.py`, NumPy and Pillow, fixed seeds) and set in Inter SemiBold (as above).
- The other `*88*` files: the brick, concrete, boards, liveries, enamel, puddles, rubble and earth of August
  1988, made for this project from this folder's own textures and seeded noise with
  `tools/paint_1988.py` (NumPy and Pillow).
- `liverywreck_albedo.jpg`: the number on it was painted over with what is left of the 9 of `liverywreck88_albedo.jpg`,
  with `tools/paint_nine.py` (NumPy and Pillow, fixed seed), run once.
- All other textures in this folder: generated or procedural assets made for this project.

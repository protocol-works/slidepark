# Depot assets

Every file in this folder was made for this project; nothing is third-party.

- `liveryrun_albedo.jpg`: working tram #14 weathered crimson-and-cream enamel livery edited for
  this project with an image model (Nano Banana) over the original band and lettering layout,
  tone-matched and horizontally edge-blended.
- `switchboard_albedo.jpg`: voltmeter dial, enamel plate, labels, traction fuse wrapper, and
  honed veined black-slate panel texture, generated and enhanced for this project with Python
  (Pillow + NumPy) and set in Inter SemiBold (`assets/shared/fonts/`, SIL Open Font License).
- `notices_albedo.jpg`: 1988 car shed corkboard with duty roster, Hollowbrook Tramways timetable,
  pit safety poster, August 1988 calendar, and foreman memos, generated for this project with
  Python (Pillow + NumPy) and Inter SemiBold (`assets/shared/fonts/`).
- `sign_albedo.jpg`, `sign_roughness.jpg`, `waysign_albedo.jpg`, `waysign_roughness.jpg`: chipped
  vitreous porcelain-enamel railway depot rules and wayfinding signs with rusted mounting holes
  and matching enamel/rust roughness maps, generated for this project with Python (Pillow + NumPy)
  and Inter SemiBold (`assets/shared/fonts/`).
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

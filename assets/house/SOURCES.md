# Picture house assets

Every file in this folder was made for this project; nothing is third-party.

- `reel.jpg`: the scenes of "The Last Summer", three by five of them, generated for this project
  with an image model and trimmed, evened out and laid out with a script (Pillow, NumPy).
  In the tenth, a script hung the ball of the last scene over the pier of the third in place of the
  moon; the thirteenth, a piano that comes down through the floors of a hotel, was generated the same
  way as the others.
- `bark_*.jpg`, `sack_*.jpg`: birch bark and sackcloth, generated for this project with an image
  model and made seamless, with height and roughness worked out from the picture by a script.
- `bark_fringe.png`: flakes of the same bark, thinning out downwards, cut by a script.
- `twigs.png`, `poppies.png`: a hanging spray of birch leaves and four poppies, generated for this
  project with an image model and cut out by a script.
- `plush_*.jpg`, `enamel_*.jpg`, `brass_*.jpg`, `steel_*.jpg`: worn velvet, chipped enamel, dented
  brass and painted sheet steel, generated for this project with an image model and made seamless,
  with height and roughness worked out from the picture by a script.
- `sundoor_*.jpg`: the lacquered double door with the sun of brass on it. The veneer was generated
  for this project with an image model; the inlay, the relief and the roughness are drawn by a script.
- `painted_*.jpg`: a door painted on canvas, generated for this project with an image model, cropped
  to the opening; the weave, the relief of the brush marks and the roughness come from a script.
- `stills.jpg`: the desert of the second visit twice, with the door of `sundoor` standing in it and
  with the back of a scenery flat in its place, generated with an image model (the desert and the
  frame) and laid out by a script (the door with its two half-moon handles, the flat and its
  stencil).
- `popcorn.jpg`: the gilt sign of the popcorn cart, generated for this project with an image model
  and cropped.
- `programme.jpg`: the cover of a programme, laid out by a script: the door of `stills.jpg` as a
  halftone on paper.
- PBR micro-detail & monochrome contrast pass: wrap-safe periodic FFT multi-scale sharpening, height
  relief, and roughness separation applied to `steel_*`, `brass_*`, `enamel_*`, `plush_*`, `bark_*`,
  and `sack_*`; edge-safe micro-contrast and roughness calibration applied to `sundoor_*`,
  `painted_*`, `popcorn.jpg`, and `programme.jpg` (Pillow, NumPy).

The cloth of the guests, which every room of 1936 shares, has no file: its herringbone, the folds and
the shade under hats and arms are worked out by `src/zones/guests/model/cloth.rs` when they are made.

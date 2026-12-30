# Lap 3 (1936 Film) visual fidelity, intersection audit & monochrome PBR upgrades

Visual fidelity, geometry intersection audit, monochrome PBR texture/micro-detail upgrades, and
frame-time improvements across all four Lap 3 1936 film rooms (`house`, `pier`, `hotel`,
`miniature`) and all six film rides (`links/reels`).

### Changed

- **Picture House (`house`):** raised tree brass collars clear of Art Deco wall sconces;
  offset the popcorn cart clear of the wooden stage steps; stopped rotating bolted escutcheon
  backplates during door rattle (eliminating overlapping V collision); trimmed the fire-shutter
  hood flush against the front pilaster clear of birch bark. Added turned brass velvet-rope
  ferrules/snap-hooks, popcorn cart cornice brackets/kettle lid/axle/foot ferrules, dark-rimmed
  enamel dish, forged sandbag clevis collar, riveted shutter foot/handles/hasp, tree collar
  nameplates, hoist rail flanges/sheaves, and wrap-safe monochrome PBR upgrades (+0 draw calls;
  `4.9 ms` today / `5.4 ms` 1936 film, `0.0%` late).
- **The Pier (`pier`):** aligned the floating/misaligned paintbrush coaxially across the
  paint-tin rim; fixed wind-machine canvas clipping into drum slats with hem weight rod and
  pillow-block caps; grounded floating jetty underside slats to the concrete tank floor with
  ledger rail and cross-bracing; replaced uniform roof breach boards with splintered planks and
  exposed purlins. Added 16 lantern gallery corbel brackets, stepped Fresnel lens prism rings,
  jetty piling hoops/cleats, painters' bridge stanchions/turnbuckles, backstage diagonal wave
  braces, punt thwarts/lantern cage, truss gussets, and FFT-periodic PBR upgrades across 8
  material sets (`3.9 ms` today / `6.2 ms` 1936 film).
- **The Hotel (`hotel`):** added `Skin::Stencil` to non-shadow-casting `slight` meshes,
  eliminating 6 solid black rectangular wall shadow artifacts in Today mode; extended the bath
  cord with a turned ceiling rosette and raised the upside-down tub and reading lamp flush
  against the gallery ceiling. Authored wrap-safe `_height`/`_roughness`/`_ao` maps across 15
  Art Deco hotel material sets (glossy cracked red piano lacquer, curled torn wallpaper, glazed
  tiles, embossed gold-foil fans, cotton-twill ticking, linen canvas, vitreous enamel signs) and
  added stepped brass sconces, ribbed cast-iron steam radiators, lobby dado inlay strips, stair
  carpet rods, and door escutcheons/plaques (`4.6 ms` today / `5.9 ms` 1936 film).
- **The Miniature (`miniature`):** fixed inverted face winding on the miniature depot slate roof
  and added ridge cap and gable clock hands; moved the back-wall picture rail off the open
  tiny-loft cutaway; fixed dust-sheet clipping into the front table lip and tiny loft. Upgraded
  `slates_*`, `paints_*`, and `sheet_*` PBR textures and added riveted brass trestle L-brackets,
  bench apron rails/vise/scale tools, bolted handwheel flange/hub nut, rolled-lip workshop lamp,
  and 35mm projector brass focus ring/gate latch/switch (`3.4 ms` today / `6.2 ms` 1936 film vs
  `10.6 ms` baseline).
- **Film rides (`links/reels`):** grounded floating outer-column beam seats with full-height Art
  Deco side standards and pedestal feet; grounded the corridor's floating doorway lamp with a
  stepped brass wall canopy; inset protruding giant brass flume screw slots with chamfered steel
  washers. Added Art Deco arch cove-light bulbs, doublet lens highlight, corridor brass number
  frames/escutcheons/hinges/gilt dado trim, crushed-velvet curtain hem, optical soundtrack
  stripe, miniature cinema tower fins/brass marquee, stage weights, and wrap-safe PBR upgrades
  across 9 `reel_*` textures (all 12 seams invisible, `0.003–0.017` mean; all 6 rides
  `3.0–5.6 ms` median, `0.0%` late).

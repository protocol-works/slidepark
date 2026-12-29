# First-loop visual fidelity, intersection audit & draw-call optimization

Two-pass visual fidelity, geometry intersection audit, PBR texture/micro-detail upgrade, and
draw-call optimization across all four first-loop buildings and four connecting rides.

### Changed

- **Observatory (`observatory`):** cleared desk chart/book and lamp/armillary overlaps, matched
  wet-patch base wetness to dry flagstones to eliminate rectangular puddle borders, and added a
  two-tier chamfered stone portal sill. Upgraded 2048px star charts (`sheets.jpg`: 1888 meridian
  log, cursive letter, red-ink star plot), gilt/marbled astronomy books (`books.jpg`), hand-rubbed
  brass patina and weathered dome plate textures, spoked brass declination setting circle,
  telescope focus-wheel/eyepiece micro-detail, grounded desk instruments (inkwell, dip pen, brass
  dividers, celestial compass), dome shutter pulleys/hoist cables, readable barrier boom stripes,
  and crisper puddle reflections (+0 draw calls).
- **Greenhouse (`greenhouse`):** fixed razor-cut ivy edges, fern/shrub brick-wall clipping,
  overhanging bed-coping moss decals, crossing fallen glazing bars, and clustered exit-post
  clutter. Upgraded the arrival splash pool with glazed turquoise mosaic tiles and segmented stone
  coping, damp mossy Victorian brick, flaking antique sage-green cast iron, sunlit 3D arched
  ferns, jagged roof-breach glass shards, arch-rib rosette/scrollwork bosses, column capital
  collars/corbels, exit gate crown ring, grounded copper watering cans, terracotta pot stacks,
  coiled garden hoses, and calmer reflective water.
- **Cinema (`cinema`):** fixed fallen exit-door/stage apron clipping, teal-slide/curtain overlap,
  floating breach bricks, ceiling-slab/lath seat impalement, hovering crash-mat corners, and
  white-halo carpet-rot cutouts. Upgraded backlit ruby-crimson Art Deco `EXIT` sign (1024x576)
  with stepped brass bezel, 2x sharpened foxed vintage posters, crimson Art Deco damask velvet
  curtains, burnished/oxidized gold-leaf relief, brass-ribbed frosted sconces, Art Deco stage
  footlights, gilded balcony medallion ribs, proscenium arch capitals/keystone, projector-port
  brass bezel + near-lens motes, scattered playbills/ticket stubs (hidden in 1988 & 1936 via
  `RUIN`), and warm right-stalls bounce lighting (-129k peak tris). Re-baked
  `quest/light/house-1936*` and `web/bake/house.{bin,png}`.
- **Depot (`depot`):** fixed coral-slide trestle saddles piercing the translucent tube, reversed
  ladder lean, office partition slicing bay-6 window, locker interior panel, floating props
  (banker's lamp, fuse, fire buckets, rail offcuts), and east-wall ivy clipping. Smoothed arched
  depot doors with a continuous timber arch rail, added roof truss knee-braces, vitreous
  cobalt-navy enamel depot/wayfinding signs with steel backing bolts and turnbuckles, August 1988
  corkboard notices/timetables, veined black-slate switchboard, inspection-pit brick
  coping/grating, porcelain pantograph/catenary insulators, brass canopy bells, and merged static
  same-material batches (-44 peak draws, 360 → 316).
- **First-loop rides & hillside (`links`):** eliminated the 360° vertical sky-dome wrap seam in
  `assets/links/hill_sky.jpg`, upgraded distant `far-tube` shells to weathered PBR with steel
  transition collars and rolled rim lips, enabled `hex_tiling` on distant canopy hills, upgraded
  the depot corrugated roof to weathered galvanized silver-slate zinc with rust blooms,
  observatory ashlar masonry, warm cream-apricot cinema plaster, and weathered fiberglass tube
  albedos. Added cut-stone breach arches with bolted iron collars, mossy concrete trestle footings
  with steel baseplates, spaced timber catwalk planks, Victorian crimson tram enamel with roof
  ventilators, twin brass saloon window rails, bulkhead roller blinds, exterior brass
  headlamps/bells, foreground climb boulders, and open-flume section batching (-98 to -109 peak
  draws per slide).

# Lap 4 ("The Late Tram") visual fidelity, intersection audit & PBR upgrades

Visual fidelity, geometry intersection audit, PBR texture/micro-detail upgrades, and triangle /
frame-time optimizations across all five Lap 4 zones (`terminus`, `cutting`, `deep-sky`, `yous`,
`last-door`) and all eight Lap 4 rides (`links/late`, `links/lucid`).

### Changed

- **Terminus (`terminus`):** fixed shelter clock/roof-bracket intersection (adding hanger collar,
  bottom finial, Victorian ridge cresting, and ticket-machine brass crank handle); fixed Great
  Clock stand-column/dais-step intersection (adding 8 wrought-iron spandrel rings and dressed-stone
  tread nosing caps); upgraded Other Yous niche rugs with woven normal + sheen and brass lamp
  finials; burnished the center compass star with cast-plate rivets and lifebuoy base bolts;
  enhanced `setts_height`, `setts_roughness`, `glass`, and `flaps` PBR textures (+0 draw calls).
- **Deep Sky & Last Door (`deep-sky`, `last-door`):**
  - `deep-sky`: grounded the floating broken diving-tower ladder and sandcastles (with wider talus
    skirts); fixed funnel-wall vertical sand UV stretch; upgraded jetty swag ropes to smooth
    7-point catenaries with iron eyelets and lantern collars/galleries/finials; replaced uniform
    seabed polka-dots with organic oval shell/pebble grains; refined Milky Way dust-lane contrast
    and lunar corona.
  - `last-door`: added mortised brass hinge leaf plates, mortise lock faceplate with bevelled
    latch/deadbolt, bevelled keyhole escutcheon, flush plinth-hugging wet cuffs, table beaded
    under-lip and front drawer panel with turned knob; enhanced seamless `paint_height` and
    `paint_roughness` with hand-brushed oil-paint grain and craquelure; added subtle dawn cirrus
    wisps and crisper diamond spectral fire; trimmed over-tessellated ribbon/ornament LODs
    (-749k peak tris / -28.9%, `13.9 -> 7.0 ms` median).
- **Cutting (`cutting`):** upgraded `boards`, `planks` (eliminating knot symmetry + adding
  `Grain::Wood` normal/albedo), `ground` (organic golden-hour park lawn bands), `hedge`, and
  `trees` PBR textures; added brushed stainless pool handrails, diving-board fulcrum roller and
  anchor flanges, capped/flanged painted tower and deck railings, parasol collar, kiosk awning
  roller/corbels, lifeguard chair footrest/pads, and merged static wheel stands/dials/scales
  (-17 static meshes, `11.0 -> 8.3 ms` median).
- **Other Yous (`yous`):** grounded the floating winch wheel on a timber-and-brass pedestal and
  added tangent-aligned brass pulley sheaves on an overhead jib post and tri-braced cage bracket
  to eliminate mid-air chain bends; added shutter guide tracks, shackle header, lift handles,
  stepped brass post collars, deck rope padeyes, pipe escutcheons, and raised brass spine ribs on
  the 10 instanced iris blades; upgraded `brass`, `plank`, `sign`, `bridge`, `hurry`, `tile`,
  `mosaic`, `stones`, and `band` PBR textures (`7.7 ms` median, p99 `12.1 -> 10.7 ms`).
- **Late Tram & Lucid rides (`links/late`, `links/lucid`):** trimmed over-dense funnel/cobweb
  tessellation on `tram-depot-terminus` (-220k peak tris, `7.6 -> 6.7 ms` median) and closed the
  stop lamp globe-to-shade gap; added brass `SKY` sign bezels, bell-cord rosettes, arrival lantern
  glazing rings, telescope dew-shield/finder rings, trough hanger clevis collars/turnbuckles,
  tighter bevelled stained-glass panes, heart-cage crown/finial, film-gate balcony footplates and
  mid-rail ties, condenser pedestal & shutter-hub collars, bolted hoop clamp lugs, spiral-bore
  brass wall footplates + pillowed ceramic glaze, and refined golden chanterelle stems (+0 draw
  calls across all 8 rides, all 16 seams invisible).

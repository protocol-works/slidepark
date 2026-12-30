# Lap 2 (Under the hill) visual fidelity, intersection audit & PBR upgrades

Visual fidelity, geometry intersection audit, PBR texture/micro-detail upgrades, and frame-time
improvements across all four Lap 2 rooms under the hill and all nine under-hill rides.

### Changed

- **Landing Hall (`hall`):** separated the arrival tube's vertical wall-flush flange from the
  sloped barrel with 16 seated dome bolts and a trimmed, hugged steel cradle; eliminated the
  bright white 1988 restored ceiling seam patch; grounded Slide 4's overturned chair against the
  trough wall. Added column dado collars, ceiling-grid collar rings, coved floor plinths,
  wired-glass staff door frames/hinges/closer, East-wall galvanized conduit runs and breaker
  cabinet, lifeguard chair rung treads, vinyl/painted micro-relief on near-wall props, and
  wrap-safe PBR upgrades across concrete, tiles, troughs, lime, and fabric (+0 draw calls;
  `13.5 ms / 35.6% late -> 9.3 ms / 0.0% late`).
- **Phase Two / Whale Hall (`whale`):** grounded the floating 1988 sun hat on folded and rolled
  striped beach towels on the front bench; replaced the S-bend valve spindle with a cast
  bevel-gearbox housing, bolted elbow flange, and 6 riser floor anchor bolts; added goalpost
  diagonal-brace baseplates and swivel couplers. Added cement mixer engine micro-detail (louvre
  backing, fuel cap, recoil starter, exhaust muffler, foot caps), trestle hinge plates and tape
  measure, hooter conduit glands and rotary isolator, glulam purlin cleats, skylight corner
  gussets, and periodic-boundary PBR upgrades on 11 texture sets (`15.1 -> 9.9 ms` Now,
  `18.7 -> 8.6 ms` 1988; 166 peak draws).
- **Cistern (`cistern`):** re-seated the protruding fallen red `BOATING LEVEL` tag flush on the
  brick pier face and refined upward-falling drip droplets. Added Victorian wrought-iron vault
  tie-rods with central turnbuckles and flush cast-iron patress plates, penstock headstock knee
  gussets, rowing boat floorboard battens and brass rowlock socket plates, warmer oxidized
  maritime brass, damp dark cast-iron PBR, 2048px wet Yorkstone flagstones, and 1024px dressed
  stone/timber/hull maps (`13.6 ms / 30.8% late -> 13.1 ms / 7.1% late`; 170 peak draws).
- **Deep End (`deep-end`):** fixed the static-shot upstairs visibility bug where `upstairs`
  (swan, boat, lockers, plunge walls, signs, valves, terrace canopy) was culled during `--shots`.
  Added glass-vault cast-iron kerb shoe brackets and hex bolts, pipe wall/floor escutcheon
  collars, stainless pool handrail anchor bolts, recessed scum-gutter drain grates, stepped
  inner brass porthole retaining bezel, pump motor nameplate/oil cups, and wrap-safe ceramic
  glaze crazing / Majolica bottle-green dado / gelcoat PBR refinements (+0 draw calls;
  `16.3 ms / 48.2% late -> 11.8 ms / 1.2% late` Now, `12.7 -> 8.9 ms` 1988).
- **Under-hill rides & whale (`links/under`, `links/whale`):** added cast-brass porthole hinge
  barrels and butterfly dog-clamps, flared brass trolley-lamp reflector brim and rail insulator
  collars, seabed pier mooring bollards/scroll brackets/life-ring J-hooks, brick culvert
  tie-rod pattress plates and conduit saddle clips, rotating-bath brass lamp conduits, resin
  drum bungs, glazed window bolt washers, and wrap-safe PBR upgrades across iron, drowned
  gelcoat, boards, glazed tiles, yellow tubes, office, beach, clock, and whale skin (+0 draw
  calls; all 18 seams invisible; all 9 links `3.2–7.3 ms` median).

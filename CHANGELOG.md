# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- First-person play through four buildings on a hillside at golden hour: the observatory, the
  flooded greenhouse, the cinema and the tram depot, joined by three waterslides and a tram back
  up to the observatory.
- A puzzle in each building that opens its way out: a valve handwheel, two flume sections and a
  sluice lever, a film reel and its hoist, a fuse and a knife switch. Things can be picked up,
  carried, fitted, put down and thrown.
- Seamless scene changes: a ride swaps one scene for the next inside a bend of tube built into
  both, or behind a tram door that fills the view, with no cut and no fade.
- The title moment: a brass SLIDEPARK logo over the observatory telescope, and a glide to the
  player's eyes on Enter.
- A HUD written in Rune over the Relic scene: prompts, objective, zone title cards, a park
  progress strip, puzzle hint labels (H), a pause panel (Esc) and render statistics (F1).
- Sound generated with Stable Audio 3 Small-SFX: ambience for every building and the hillside,
  footsteps by floor, carrying, puzzle machinery, rides and the title. M toggles it; `--mute`
  starts silent.
- Baked light: lightmaps and irradiance volumes from Relic's CPU path tracer, cached in `cache/`,
  at draft or final quality.
- Headless modes: `--playthrough` (with `--hud` for the composited HUD), `--shots`, `--seams` and
  `--hud-tour`.
- Play in the browser: `scripts/web-build.sh` builds a static WebGPU site with the light
  prebaked (`--export-web`), a Rune loading screen that counts the real bytes of a download of
  about 215 MB, sound after the first click, and pointer lock. `.github/workflows/pages.yml`
  publishes it to GitHub Pages.
- Phones and tablets in the browser: a floating stick under the left thumb, drag to look on the
  right, thumb-sized Use, Drop, Throw, Jump, Torch and Pause buttons that show only when they do
  something, tap to start, a pause panel that works by tap, touch names on every hint, a HUD
  scaled for small screens that keeps clear of the notch, a card asking to turn the phone
  sideways, full screen and a wake lock on the first tap, and smaller textures and fewer pixels
  so the park fits a phone's memory and GPU. `--mobile` previews the texture path natively.
- An installable browser build: a web app manifest and Home Screen icons (rendered by
  `--icons`), so the park opens fullscreen from the Home Screen. On an iPhone, where Safari
  allows no page fullscreen, the title shows a one-time card explaining Add to Home Screen.
- Render quality: Low, Balanced, High or Auto on the pause panel and `--quality` (`?quality=` in
  the browser). Auto picks a preset from the GPU and steps down while frames stay slow.
- Temporal anti-aliasing: TAA and Upscaling switches on the pause panel, `--taa
  off|native|upscaled` (`?taa=` in the browser), on and upscaling by default. TAA replaces SMAA
  and settles thin wires, fences and foliage that crawled; with upscaling, Balanced and Low
  render at 67 % and 50 % and TAA rebuilds the full resolution, so they look sharper than the
  stretched 80 % and 60 % did, for less. A change of scene, a respawn or a restart starts TAA
  over, so nothing of the old view lingers, and captures let it settle before they are saved.
  `--quality` now applies to captures too. On a display over 1.5 times the pixel budget, TAA
  runs at the stretched scale instead of upscaling, unless upscaling was picked.

### Changed

- The greenhouse flood is real water instead of a mirror: faint ripples waver the reflection
  of the ironwork, and the floor tiles and the pool's mosaic show through a green, silty body
  that darkens with depth.
- Leaves, grass, reeds, ivy and the cinema's torn screen let light through: backlit by the low
  sun or the projector they glow yellow-green or warm white instead of going flat and dark.
- Cut-out foliage, ivy, torn plaster, decals and the slides' broken panels have smooth edges at
  High quality (alpha-to-coverage on the 4x MSAA target) instead of jagged ones.
- Walls and floors hold up close: a fine stone or wood grain tiled over the plaster, concrete,
  brick, stone and boards hides where their textures repeat, and the joints of the
  observatory's ashlar and flagstones, the depot's brickwork and setts and the cinema's tiles
  sink in by parallax occlusion when seen at an angle. The grain is drawn at load, so the
  download grows only by the observatory's four small height maps.
- Browser and runtime performance: raw file bytes are evicted from memory as each scene finishes
  building and intermediate height/OpenGL-normal images are dropped after derivation; FLAC sound
  decoding runs incrementally (3 sounds/frame with live progress) instead of blocking the browser
  loading screen; Observatory pre-warms its GPU textures, meshes and pipelines under `WarmBudget`
  behind the loading curtain before frame 1; the hillside foliage CPU mip cache is freed once
  world loading finishes; the compositor rests at 0 % GPU when paused; the Auto quality governor
  resets on scene switches; and HUD anchor occlusion raycasts are skipped off-screen and cached
  when stationary.
- Texture and geometry budgets: every zone now stays under 300 MB of decoded RGBA8 textures and
  2048 px per texture (-607 MB VRAM and -56 MB on disk across the web payload), and batched
  depot/hillside meshes plus Relic's mirror-pass culling (`with_reflect_in_mirrors(false)`) bring
  the greenhouse (<345 draws, <1.35M tris), depot (<336 draws, <705k tris) and outdoor slides
  (<330 draws, <1.04M tris) comfortably under the 400-draw and 1.5M-triangle budgets.
- Updated Relic to `ddbb412` (PR #115 Wave 7: mixed-precision `f16` PBR + adapter-masked
  `subgroups` scalarized light loop + automatic `CoatedSurface` specialization, opt-in
  `water-ripples` 2D shallow-water sim, opt-in `grass-blades`, and opt-in `lens-flare`):
  - Enabled adapter-masked `.with_subgroups(true)` alongside `.with_hdr_compact(true)` and
    `.with_shader_f16(true)` in `src/app/boot.rs`, `src/app/window.rs`, and `src/render.rs`.
  - Enabled `water-ripples` on Greenhouse's flooded floor (`src/zones/greenhouse/water.rs`,
    `src/zones/greenhouse.rs`) with deterministic ceiling condensation drips into the nave.
  - Wired subtle golden-hour `lens-flare` (`LensFlareConfig`: intensity `0.055`, threshold `2.6`,
    chromatic distortion `0.35`, anamorphic stretch `0.45`) in `src/look.rs`, active on `High`
    quality and masked off on `Low` / `Balanced` presets (`src/quality.rs`).
- Updated Relic to `a0dde9d` (PR #113 Wave 6: motion-bounded planar reflector & water caching,
  stained-glass volumetric gobo beams + room-AABB `with_bounds` clipping, analytic Snell water
  refraction + underwater TIR, and parallel native pipeline pre-compilation):
  - Enabled motion-bounded planar reflection caching (`with_cache_motion_threshold(0.015, 0.008)` +
    `with_redraw_interval(2)`) on Greenhouse's flooded floor (`src/zones/greenhouse/water.rs`),
    dropping Greenhouse playthrough peak from `362` draws / `1.43M` tris to `203` draws / `0.76M`
    tris (`-44%` draws, `-47%` triangles) with zero reflection artifacts.
  - Wired room-AABB `.with_bounds(min, max)` onto Greenhouse, Cinema, and Depot `LightShaftConfig`
    so volumetric shafts stop cleanly at building walls/windows and skip outside empty-space steps.
- Updated Relic to `4935df9` (PR #112 Wave 5: 13–15× faster CPU frustum cull, static
  auto-instancing, 2–3× faster `ssao:blur`, opt-in `SHADER_F16` post-FX shaders, and engine-wide
  SSAO/SSR/light-shafts temporal stability fixes):
  - Enabled adapter-masked `with_shader_f16(true)` on `RelicConfig` (`src/app/boot.rs`,
    `src/app/window.rs`) and `GpuContextOptions` (`src/render.rs`) with graceful `f32` fallback on
    non-`f16` adapters.
- Updated Relic to `f2f93a0` (PR #109 & #110: 4-mip linear-depth VBGI 2.41× faster, motion-gated
  unrolled TAA resolve 2.21× faster, zero-blit-ping-pong Bloom 2.22× faster, opt-in
  `volumetric-clouds` and stereo XR primitives).
- Upfront full-park GPU pre-warming (`WarmQueue`): behind the browser loading screen (and on
  desktop startup), Slidepark now pre-compiles every zone's, link's, and PostFX stage's WGSL
  pipelines (SSAO/VBGI, SSR, light shafts, contact shadows, bloom, TAA, SMAA, FXAA, AgX
  composite) — warming Observatory last so it is 100% resident when the curtain lifts, and
  eliminating mid-gameplay shader compilation stutters.
- Upgraded the pause menu into a tabbed **Settings Overlay** (`Esc` or `,`) with live Graphics
  controls (Quality preset, TAA/Upscaling, Anti-Aliasing `Off`/`FXAA`/`SMAA`/`TAA`, Render Scale
  `50%`/`67%`/`85%`/`100%`, SSAO/VBGI, Wet Floor SSR, Light Shafts, Bloom, Film Grain & Vignette,
  and Field of View `60°..=100°`) and Controls & Audio settings (Mouse Sensitivity, Invert Y-Axis,
  Audio Mute, Master Volume, Performance Overlay / GPU Timings `F1`, and Reset Defaults).
- Upgraded the `F1` Performance Overlay to request adapter-masked `TIMESTAMP_QUERY` via Relic's
  `GPU_TIMING_FEATURES` and display live per-pass GPU timings (total + active passes) with zero
  HUD rebuilds and graceful fallback when timestamp queries are unavailable.
- Updated Relic to `0f14a0f` (PR #107 & #108: opt-in `foliage-wind` GPU vertex sway, opt-in
  `water-caustics` underwater caustics & shoreline foam, `RelicConfig::with_hdr_compact(true)`,
  granular WASM features, and roughness-/normal-map-aware stochastic Hi-Z temporal SSR):
  - Enabled `foliage-wind` across Greenhouse ferns/shrubs/vines and outdoor hillside foliage (0%
    CPU cost), `water-caustics` + shoreline foam on Greenhouse's flooded floor,
    `RelicConfig::with_hdr_compact(true)` in both desktop and browser Rune apps, and stochastic
    temporal SSR (`look::with_wet_reflections`) on Observatory and Depot wet floors/puddles.
- Updated Relic to `ce0501b` (PR #105: XeGTAO depth-mip SSAO & specialized tonemap/composite
  speedups, temporal half-res light shafts, planar reflection `with_max_draw_distance`, compact
  `Rg11b10Ufloat` HDR, octahedral PCSS point shadows, opt-in `wide-lines` / `postfx-cinematic`):
  - Enabled temporal light shafts (`with_temporal(true)`) at 24 steps across Greenhouse, Cinema,
    Depot and hillside links, wired `with_max_draw_distance(32.0)` on Greenhouse's planar water
    reflection, and enabled compact `Rg11b10Ufloat` HDR (`with_hdr_compact(true)`) with graceful
    `Rgba16Float` fallback.
- Updated Relic to `4f5b5d0` (PR #97–#104: lean `StandardMaterial` PBR shaders, on-demand
  `HiZPyramid` culling, cross-scene `warm_scene` + `GeoBatch` geometry-mismatch fix for instanced
  meshes, Chrome WebGPU Hi-Z/SPD storage-texture aliasing and `RenderBundle` `StencilReadOnly`
  fixes, `RelicConfig::web()` single-sample browser defaults, and opt-in Rune feature trimming):
  - Trimmed `rune` to `default-features = false` (keeping native desktop windowing/PNG features
    under `cfg(not(target_arch = "wasm32"))`), switched browser boot to `RelicConfig::web()`,
    enabled fat LTO + `panic = "abort"` + single codegen unit + symbol stripping in
    `scripts/web-build.sh`, overlapped `app.js` module import with `app_bg.wasm` download in
    `web/index.html`, and upgraded `.github/workflows/pages.yml` with `vorbis-tools` (`oggenc`),
    prebuilt `wasm-bindgen-cli` (`taiki-e/install-action@v2`), and targeted `rust-cache`.
- Updated Relic to `42339c7` (PR #94 & #95: 20-byte compressed `GpuVertex`, Forsyth vertex-cache
  optimizer, single-encoder offscreen passes & IBL/Atmosphere/LUT/Gobo bakes, GPU-side
  `TextureBudget` downsampling, `wgpu::util::StagingBelt` ring-buffer dynamic uploads, in-place
  `InstanceBvh::refit_all`, kinematic `CharacterController`, projected `DecalPass`, 3DGS OIT/hybrid
  transparency, compute SPD mipgen, opt-in Radiance Cascades dynamic GI, and GPU Hi-Z indirect
  culling):
  - Enabled `compute` and `ktx2` on `relic` (GPU Hi-Z indirect culling + compute SPD mipgen with
    graceful non-compute fallback) and `ogg`/`vorbis` on `kira`; applied
    `MeshData::optimize_vertex_cache` to large meshes (`> 256` triangles) after baking.
- Updated Relic to `9f6ad0e` (PR #90–#93: Chrome Tint WGSL hotfix, opaque Z-prepass + Z-binned
  clustered lighting, static shadow map caching + amortized distant cascades, static `RenderBundle`
  caching, temporal quarter-res VBGI/SSAO, Dual-Kawase bloom, zero-churn Rune UI invalidation
  during 3D-only animation, batched mipgen submits, and PostFX pipeline pre-warming):
  - Enabled temporal reprojection (`with_temporal(true)`) on half-res VBGI (`High`) and
    quarter-res multi-bounce SSAO (`Balanced`), cutting steady-state HUD rebuilds to near zero.
  - Wired per-instance `InstancedMesh::with_lod_level` on hillside boulders (`40 m` / `95 m`) and
    multi-card hillside foliage/crown meshes (`65 m`), and pruned 31 unreferenced legacy texture
    files (`~32.6 MB`) from `assets/`.
- Updated Relic to `679487f` (PR #85, #86 & #87: 4-wide SoA QBVH + `pulp` SIMD frustum
  culling/physics broad-phase, per-cascade/spot shadow frustum culling, half-res bilateral SSAO,
  multi-bounce colored AO, Visibility-Bitmask SSGI + bent normals, multi-scattering GGX energy
  compensation, coverage-preserving alpha-cutout foliage, stochastic microfacet glints, Mikkelsen
  hex-tiling, procedural Rayleigh/Mie sky+IBL, screen-space dithered LOD, and `Scene::pick_within`):
  - `Balanced` quality runs half-res multi-bounce SSAO; `High` enables half-res Visibility-Bitmask
    SSGI (`gi_intensity: 0.65`) for 1-bounce golden-hour colored indirect light.
  - Enabled coverage-preserving cutout foliage (`with_cutout_mip_coverage(true)`) across
    Greenhouse, Depot, and Hillside foliage; restrained stochastic microfacet glints
    (`with_glints(0.18, 96.0)`) on wet stone, pool tiles, and damp concrete; and zero-LUT
    hex-tiling (`with_hex_tiling(true)`) on hillside meadow ground, planter soil, and depot
    concrete.
- Updated Relic to `d6fa4e9` (PR #82, #83 & #84: shared scene uniforms, separable SSAO blur,
  specular AA, cross-faded CSM with rotated Poisson PCF, rippled planar reflectors, mirror-pass
  culling, backlit translucency, projected spot gobos, decoupled studio fill, height-modulated
  material wetness, energy-conserving SSR, sky-masked light shafts, staged scene pre-warming and
  texture residency budgets):
  - Wired staged `RelicConfig::on_prewarm` (`WarmBudget`) ahead of seam crossings, `TextureBudget`
    (`max_texture_dim: 1024` on `Low`) and restrained `ContactShadowConfig` on `High`.
  - Observatory and depot floor puddles carry animated rainwater micro-ripples; wet stonework,
    greenhouse plinths/pool tiles, damp cinema stage boards and depot concrete use physical
    `StandardMaterial::with_wetness`; the cinema projector casts a B&W film gobo across the
    breaching teal slide; greenhouse and depot light shafts enable `sky_mask`; and hillside links
    and depot decouple cool studio fill via `set_studio_fill_intensity` for warm golden-hour
    shadows.
- Structural 3D model pass across all four buildings and rides: flanged observatory wall pipes,
  counterweighted barrier boom, sunbeam dust motes and sill ivy; greenhouse bolted column
  baseplates and slide-mouth cradle straps; cinema breaching-slide cradle/collar, grounded raked
  seat standards and brass exit-door hardware; depot chocked spare wheelset, clamped switchboard
  conduit and seated bogie springs; grounded hillside trestle footings/benches/trees, ribbed
  Victorian greenhouse cupola dome and tram wheel flanges/step hangers.
- Visual craft across all four buildings and rides: upgraded weathered observatory ashlar stone,
  softer rainwater puddles, warm desk-lamp lighting and a sealed stone portal sill; richer coral
  gelcoat slides, calmer sunside haze, luminous flooded-floor reflections and veined lily pads in
  the greenhouse; lifted right-side cinema stalls, a pillowed crash mat and a brighter proscenium
  sunburst; a detailed brass-and-porcelain depot switchboard, matching working-tram advert cards
  and upgraded tram #14 livery; recessed slide-flume ribs, warmer slide water, shimmer-free tram
  cabin woodwork, and photographic golden-hour sky, forest canopy and tree bark on the hillside.

- Hero-prop geometry upgrades across all four buildings: Observatory brass refractor (stepped
  optical tube rings, knurled rack-and-pinion focuser knobs, vernier RA/Dec setting circles,
  collimation-screw finder rings) and beaded brass armillary sphere on a turned pedestal;
  Greenhouse Victorian iron spandrel rings and bolted standpipe valve bonnet with quadrant rack;
  Cinema stepped-lens 35mm projector with twin film reels, frosted-glass/brass Art Deco wall
  sconces and 3D sculpted proscenium sunburst; and Depot driver's master controller, 5-spoke
  handbrake wheel, visored brass cyclops headlight and slatted lifeguard cowcatcher.
- Animated dry-to-flowing water on slide unlocks: Observatory and Greenhouse slide mouths stay
  visibly dry until their puzzles are solved, then cascade water and splash froth down the flume
  while smoothly ramping `NodeMut::set_wetness` on the slide bore with zero frame-loop allocations.

### Fixed

- Every change of scene is within the seam test's limit again with temporal anti-aliasing off:
  updated Relic to `270dcb5` (PR #116), which on a cut also drops the ambient occlusion, bounce
  light and light shafts built up over the frames before, not only the anti-aliasing's history.
- Cinema exit door no longer clips into the adjacent pilaster plinth when swung open.
- Smooth stair and small-edge walking in the character controller: removed the horizontal step-up
  lunge, made grounded vertical/step-down sweeps strictly vertical so sharp edges never deflect the
  player sideways, and replaced 3D camera lag with a vertical-only critically damped eye spring.
- Faster slide seam joining at start-up (`src/links/seam.rs`): AABB-culled, candidate-first local
  BVH sweeps (`MeshData::raycast_sided` with precomputed per-candidate local AABBs and inverse
  transforms) cut total 3-slide join time from ~35 s to ~0.8 s (44x faster).
- Greenhouse puzzle and teal slide bore: flume trough and barrier chain now sit strictly outside
  the rolled slide rim with zero penetration into the bore, paired with a compact cast-iron
  standpipe valve and grounded A-frame trestles.
- Cinema projector hoist switchbox: rebuilt as a 1930s Art Deco wall-mounted switchbox with
  conduit, brass bezel, pilot lamp, and a front-slot lever that pivots cleanly forward.
- Depot slide breach, tram doorway and Observatory arrival: cleared exterior depot roof purlins,
  annex truss rafter, brick partition wall and east-gable doorway weather quad across the slide
  and tram paths, opened the Observatory stone drum portal for full tram clearance, and added
  automated 3D triangle-intersection clearance regression tests (`src/links/clearance_tests.rs`).

[Unreleased]: https://github.com/protocol-works/slidepark/commits/main

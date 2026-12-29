# slidepark on Meta Quest

A native OpenXR app for Meta Quest 3 and 3S. It lives in its own workspace outside the main
crate so the desktop and browser builds never pull in OpenXR or Android dependencies.

**It does not build at the moment.** slidepark's Relic draws with Rune's own graphics layer
(`rune-gpu`), but its OpenXR bridge `relic-xr` is still written for wgpu 30, so the compiler stops
in `relic-xr`. The last Relic it fits is `2f2bb9fa`, slidepark's pin before the move. What follows
holds again once `relic-xr` has made the same move; `env.sh` and `patches/` then have to change
with it, as they patch wgpu's Vulkan code.

```bash
RELIC_DIR=../relic quest/run.sh zone=observatory   # build, install, start, follow the log
RELIC_DIR=../relic quest/run.sh --build-only       # build out/quest/slidepark.apk
ASTC=0 RELIC_DIR=../relic quest/run.sh --build-only # skip ASTC KTX2 transcoding
```

`RELIC_DIR` points at a Relic checkout with Android/OpenXR support in `relic-xr` and VR rendering
features in `relic-render`. See `env.sh` for the Android SDK/NDK requirements.

| File | Purpose |
|---|---|
| `src/run.rs` | Android `NativeActivity` lifecycle (`InitWindow` wait), OpenXR loop, streaming & audio loader |
| `src/hud.rs`, `src/hud/{banner,pins,tracker,canvas}.rs`, `src/menu.rs`, `src/overlays.rs` | Embedded `Inter-SemiBold.ttf` SDF peripheral VR HUD (`-21°`), transient arrival/`1988`/`Farewell` banner, 3D diegetic world-space Exit & Hint pins, and Left-Menu VR Settings Overlay |
| `src/hands.rs`, `src/hands/` | The gloves: reaching, holding, using what is held, wheels and levers, what the HUD teaches about them |
| `src/acting.rs` | Somebody who plays a room by its script with two hands, for the tests and for `examples/hands.rs` |
| `src/play.rs`, `src/rig.rs` | Headset and controller mapping to game input; tracked space origin |
| `src/draw.rs` | Single-pass `VK_KHR_multiview` (`1×/2×/4×` MSAA + `FFR`) and 2-pass stereo drawing, SpaceWarp motion pass |
| `src/pack.rs` | Reads staged assets and shipped light bakes from the APK |
| `src/settings.rs` | Runtime `debug.slidepark.*` property overrides |
| `bake_vr.py`, `transcode_astc.py` | Offline Mac VR procedural LUT baker (`cache/vr-bake/`) & cached ASTC KTX2 transcoder (`cache/quest-astc/`) |
| `src/warm.rs`, `examples/arrivals.rs` | Puts scenes on the GPU before they are seen; plays the script on the desktop with streaming, and names every frame that takes long and all that is made for it |
| `examples/stereo.rs`, `examples/snap_grasps.rs` | Headless desktop side-by-side stereo PNG capture (with `every`, a picture for each tick, to look for flashes) and 5-sheet studio `GraspPose` contact-sheet generator (`out/vr-grasps/`) |
| `examples/hands.rs` | Pictures of a room of the third lap played with two hands, with the gloves and the HUD |

Controls: left stick walks (press to run), right stick snap-turns 30° (or smooth-turns with
`turn=smooth`), **Left Menu button** toggles the floating VR Settings Overlay (point with the right
controller laser and pull Right Trigger to switch Preset, `1×/2×/4×` MSAA, Render Scale, Turn/Move
Mode, Comfort Vignette, Audio Mute, 3D Puzzle Hints, Live Telemetry `Stats`, Zone Jump across all 12
rooms, or Reset Position), **Left X** toggles 3D diegetic Puzzle Hint markers on foot, either gloved
hand grabs loose items directly within palm reach (`<= 0.34 m`), locks onto nearby graspable items
(`<= 2.15 m`, bounded by Slidepark's `2.20 m` eye-reach and line-of-sight puzzle envelope) with
Grip/Trigger and flicks the wrist back/up to launch them along a gravity parabola
into the waiting palm, physically locks onto rotary valve wheels/clamps/dials/taps and hinged
levers/switches within reach to turn or pull them `1:1` (or pokes push-buttons with a fingertip),
and unhooks the chest-holstered brass flashlight (pull trigger while holding the torch to switch its
beam), A jumps, and once the Then-and-Now Goggles are found on the second lap, raising either
gloved hand to your temple/brow and clicking Grip/Trigger (or pressing Left Y) switches between
today and August 1988.

In the summer of 1936 a hand that holds something has a second use for its other button:

- **Goggles**: raised to the brow it switches the year, and what the hand holds comes along.
- **Colour, and putting things where they belong**: touch or point at something and press. Touching
  alone never passes colour on. A thing let go of gently where it belongs is put there as well.
- **Changing places**: hold a grey thing up at arm's length so that it covers its double in the
  picture. A ring closes round it, and after half a second the two have changed places.
- **Pouring**: tip the can over, or press.
- **Throwing** at a mark is helped as with the mouse: thrown roughly at it, it hits.
- **Wheels, levers and buttons** can be pointed at and worked from where one is: hold the button and
  turn or pull as if the thing were in the hand.

The HUD names the button on the prompt (`TRIGGER`, `GRIP`, `HOLD UP`, `THROW`) and tells each of the
first three in words until it has been done once. Everything can be reached sitting down.

On a ride the room follows the course of the ride, never its tilt, and turns by no more than 2.5
radians a second, gently at both ends; where the ride drops straight down it does not turn at all.

The headset must have developer mode enabled for the signed-in account.

## Settings & VR Presets

Every setting is passed to `quest/run.sh` as `NAME=VALUE` (or set via
`adb shell setprop debug.slidepark.<name> <value>`):

- `preset=crisp|performance|balanced|fidelity|raw` (default **`crisp`**):
  - `crisp` *(Default on Quest 3)*: `scale=0.64` (`1076×1126`/eye) + `ffr=high`
    (`XR_FB_foveation_vulkan`), `msaa=2` (`LAZILY_ALLOCATED` GMEM `2×` Multiview MSAA + non-foliage
    architectural cutout `alpha_to_coverage`) + single-pass `VK_KHR_multiview`, `refresh=80`,
    `space_warp=1` (`40→80 Hz` AppSW), `aniso=2`, `lod_bias=-0.20`, Direct AgX tone mapping +
    `XR_FB_composition_layer_settings` (`QUALITY_SHARPENING` alongside `SpaceWarp`), `SHADER_F16`,
    `2048²/1024²` streamed ASTC, warm emissive-tinted foliage, sunbeams, dust motes, glossy puddle
    fallbacks, env-only water, 1-cascade `1024²` hardware-PCF shadows.
  - `performance` *(Quest 3S & extra headroom)*: `scale=0.65`, `ffr=medium`, `drs=1`, `msaa=1` +
    single-pass `VK_KHR_multiview`, `refresh=80`, `space_warp=1` (`40→80 Hz` AppSW), `aniso=8`,
    Direct AgX + `SHADER_F16`, `1024²/512²` ASTC.
  - `balanced`: `scale=0.75`, `Graded(Low)` HDR composite, `csm=2`, `shadow_atlas=2048`.
  - `fidelity`: `scale=0.85`, `msaa=4`, keeps detail/translucency/coats.
  - `raw`: unmodified desktop scene for A/B benchmarking.
- Individual overrides:
  `zone=observatory|greenhouse|cinema|depot|hall|whale|cistern|deep-end|house|pier|hotel|miniature|`
  `terminus|deep-sky|cutting|yous|last-door`,
  `lap_two=0|1`, `pick=1..5`, `reels=0..3` (the picture house of the third lap with so many of its
  reels back; the pier, the hotel and the miniature each start with their own number),
  `late=0..3` (the last lap with so many constellations lit), `then=0|1`,
  `scale=`, `msaa=1|2|4`, `ffr=off|low|medium|high|high_top`, `drs=0|1`,
  `lod_bias=-2..2`, `refresh=72|80|90`, `space_warp=0|1`, `multiview=0|1`, `aniso=1..16`,
  `finish=direct|low|balanced|high`, `prepass=0|1`, `mirrors=full|glossy|off`,
  `water=planar|env`, `csm=1..4`, `shadow_quality=low|medium|high`, `shadow_atlas=512|1024|2048|4096`,
  `sunbeam=0..3`, `translucency=0|1`, `decals=0|1`, `foliage=0.25..1.0`, `foliage_shadows=0|1`,
  `dust=0..1`, `turn=snap|snap45|smooth`, `move=smooth|teleport`, `comfort=0|1`, `streaming=0|1`,
  `script=0|1`, `mute=0|1`, `still=0|1`, `flip=<seconds>`, `without=<comma-separated parts>`,
  (parts for measuring, such as `lamps`, `dust` or `layers`; `spots` puts a small round lamp where
  each spot light shines; `mesh:NAME` is what has this name, `shape:NAME`, `cloth:NAME` and
  `near:NAME` only its triangles, its maps and coats, or all but the coarsest of its shapes; a name
  may end in `*`),
  `film=off|0..8` (for measuring, like `flip`, which changes the year every so many seconds: the grey picture of 1936 left out, or with so many patches of colour),
  `lamps=0..16`, `thin=0|1` and `clusters=0|1` (for measuring: at most so many lamps at once in the
  third lap, whether its meshes are thinned, and whether the engine sorts five lamps or more into
  parts of the picture), and `occlusion=0|1` (what the GPU leaves out by itself: `0`, as it is by
  itself, nothing; `1` what lies behind something else, without foveation).
  `sharpen=0|1|2` is what the compositor sharpens the picture with as it enlarges it: nothing, its
  cheap filter, or, as it is by itself, its best.
  `still=1` holds the head level where the player stands, whatever way the headset lies, and nothing
  else: the game, its lamps and SpaceWarp go on. Use it to compare runs of different days.

## The third lap on the headset

The four rooms of 1936 and their seven slides are built for a desktop. While one loads, `src/vr/`
makes it lighter, on the headset only; the flat game never runs any of this.

- **Lamps** (`vr/lamps.rs`): each room has a plan for how many lamps burn at once: 16 in the hotel,
  8 in the other rooms, 4 on a slide. Those that matter most from where the player stands are lit,
  and the ones at the limit fade instead of switching.
- **The light of 1936** (`src/bake/film.rs`): every lamp that shines on a pixel costs it as much as
  the rest of the picture, so the lamps of that year which never move, shadows and all, are baked
  into a second light on top of today's (`quest/light/<room>-1936.{png,bin,hdr}`). It takes the
  place of the first when the year changes, and stays on the GPU, so that the change costs no
  upload. A lamp that a puzzle moves or makes brighter adds what is not baked, and at most two such
  lamps burn at once, such as the lighthouse and the follow spots. Most views have none, and the
  miniature has no shadow map either: its table throws a baked shadow, and what lies loose throws
  none. Where a puzzle or the evening changes the lamps, there is another such light (`-1936-2` and
  so on; `src/bake/shown.rs` chooses): one for each way the lamp over the hoist blinks, one for
  the house with its lamps down, two for the heights at which they stay on its last evening, and one for
  the pier once its lantern burns. The flat game knows nothing of it.
  The bake lets light through where the lamp's shadow map does: far from the lamp its bias is metres
  deep, and the rooms were lit that way. The shine on brass and lacquer comes from a picture of the
  room with its lamps that everything reflects (`src/bake/mirror.rs`, the `.hdr`); the even light that
  comes with it is taken out of the bake again. It falls on every bump of a wall, whether the lamp
  reaches that wall or not, so all lamps together give no more of it than the dark quarter of the
  room has; with more, dark plaster looks like crumpled foil. It is one picture for the whole room,
  so the broad sheen of a lamp close by is missing. What that picture shows wrongly is painted
  otherwise on the headset (`src/vr/apply/summer.rs`): the pier's
  black drapes, which live on highlights alone, are lighter, and the miniature's reel has no bumps.
  Known and left: when the picture house shows its
  film in colour, the ceiling under the balcony, which hardly a lamp reaches, is almost twice as
  bright as with the lamps themselves, and grey instead of brown. The giant set outside the miniature's window has the light of
  one more layer of probes.
  The model on the miniature's table has a finer light of its own (`src/bake/model.rs`,
  `quest/light/miniature-1936-model*`), with the shadows of its buildings, tubes and trees on the
  hill. Only what stands still throws one: nothing that a puzzle moves leaves its shadow behind.
  What lies in deep shadow there, or is painted as one, is a mesh of its own with dull paint, since
  the picture that everything reflects does not know that the model is in its own way.
  When the shape or the lamps of such a room change, bake it again (about a minute):
  `cargo run --release --manifest-path quest/Cargo.toml --example film_light -- hotel`, from the root
  (several rooms can be named). Beside each light a `.txt` says what it was made of, and a test
  (`src/bake/record.rs`) fails when a room no longer has that shape or those lamps.
- **Grain** (`src/vr/apply/grain.rs`): detail maps need a shader of their own, a quarter of the frame
  in the hotel, and are left out. Timber that has no other picture gets its grain as an ordinary one.
- **Triangles** (`vr/thin.rs`, `vr/apply/shapes.rs`, `vr/apply/levels.rs`): a surface may be off by
  what one pixel covers from the nearest place the eyes get to, and its textures, baked light and
  shading stay where they were. What there are many of, seats and audiences, gets coarser shapes
  with distance, and from eight metres on they may be off by a whole pixel instead of half of one.
  In the picture house, full of guests on its last evening, that begins at four metres for the seats
  and at six for the guests. Nearer than that guests stay as they were built, because fingers and
  frills do not survive any thinning.
- **Pixels** (`vr/crowd.rs`): with its last reel back the picture house is full in 1936, and the picture
  is an eighth less wide and high for as long as one is in that room and that year.
- **Draws** (`vr/apply/gather.rs`): guests and chandeliers of the hotel are one skinned mesh each.
- **Shadows and small things** (`vr/apply/summer.rs`): meshes called `flat-...` are left out, but
  for the ropes along the lighthouse's stairs, and what is small or stands in a corner of its own
  throws no shadow. At most one lamp of a room does. Its shadow map is drawn again only when
  something in it moves, so what never rests (the tram and the conductor of the miniature) is not in it.
- **Air** (`vr/air.rs`): the hotel and the picture house have a little fog instead of the shafts of
  light, or whatever no lamp reaches would be black.

To see it without a headset, and what a picture is spent on, from the root, once `quest/run.sh` has
put the assets together:

```bash
cargo run --release --manifest-path quest/Cargo.toml --example stereo -- \
  out/quest/assets OUT_DIR hotel auto crisp - list
```

Add `alive` to draw the lamps of 1936 as they are instead of baked, for comparison, and `follow` to
set them in every frame as the app does, for a room whose lamps are just going down.

## Zone Streaming & ASTC KTX2 / VR Bake Pipeline

By default in full-park play (`streaming=1`), `ZoneStreamer` (`src/streaming.rs`, feature
`streaming`) keeps only the reachable `3–4` scene window resident in RAM/VRAM while pre-decoding
upcoming zone/link textures and shipped lightmaps on a background thread, unlocking `2048²` color
and `1024²` normal ASTC texture caps.

`quest/run.sh` runs `quest/bake_vr.py` (`cargo run --release -- --bake-vr cache/vr-bake`) followed
by `quest/transcode_astc.py` after `scripts/web-assets.py` (skip with `ASTC=0`):

- Color / albedo / emissive: **ASTC 6×6 SRGB** (`2048²` cap; `ASTC_2K=0` for `1024²`)
- Normal maps: **ASTC 4×4 UNORM** (`1024²` cap; `ASTC_2K=0` for `512²`)
- Data maps (roughness / AO / metallic / mask): **ASTC 6×6 UNORM** (`512²` cap)
- Pre-baked VR LUTs: `vr/caustic_lut.ktx2` (**ASTC 4×4 UNORM**, `512²` crossing Voronoi + 5-wave
  Jacobian caustic lattice) and `vr/deep_end_grime.ktx2` (**ASTC 6×6 UNORM**, `1024²` 3-octave
  `deep-end` grime/lime/mould/drip atlas), falling back cleanly to procedural VR WGSL when absent.
- A packed texture is unpacked in main memory too when it is loaded. Once a scene is on the GPU it
  lets go of all pixels that no later scene is built with (`ZoneStreamer::release_pixels`).
- Shipped lightmaps (`bake/*`) and CPU-derived maps (`*_height*`, `*_normalgl*`) stay untouched.

GPU texture VRAM drops from ~1.72 GB desktop (~347.5 MB at `512²` RGBA8) to **107.4 MB** (`1024²`/`512²`
ASTC), and `Assets` (`src/assets.rs`) prefers `.ktx2` automatically when present.

## Quest 3 Performance Summary

Measured on Quest 3 (`Adreno 740`, `still=1 mute=1`, `SHADER_F16` unlocked, Direct AgX,
`VK_KHR_multiview`, `XR_KHR_visibility_mask`, `XR_FB_space_warp`, `XR_EXT_performance_settings`
Boost, `1024²/512²` ASTC):

| Zone | Initial baseline (`840×880`, 4× MSAA) | Multiview + AppSW (`1260×1320`, 80 Hz) | 4× MSAA + AppSW (`1092×1144`, 72 Hz) |
|---|---|---|---|
| **observatory** | 10.1 fps (17.1 ms CPU, 372 draws) | **40.0/80 Hz locked** (3.6 ms CPU, 148 draws) | **36.0/72 Hz locked** (4.1 ms CPU, 233 draws) |
| **cinema** | 24.5 fps (7.8 ms CPU, 246 draws) | **38.4/80 Hz** (3.5 ms CPU, 134 draws) | **30.1/72 Hz** (5.0 ms CPU, 238 draws) |
| **depot** | 17.1 fps (14.3 ms CPU, 414 draws) | **25.3/80 Hz** (4.2 ms CPU, 137 draws) | **23.3/72 Hz** (5.4 ms CPU, 230 draws) |
| **greenhouse** | 11.3 fps (14.3 ms CPU, 306 draws) | **26.6/80 Hz** (4.0 ms CPU, 121 draws) | **21.4/72 Hz** (4.5 ms CPU, 205 draws) |

Use `preset=crisp` (default) for Quest 3 (`1075×1126`/eye + `FFR High`, `1024²` shadow atlas,
`40→80 Hz` AppSW), or `preset=performance` for Dynamic Resolution Scaling (`drs=1`, `FFR Medium`)
and Quest 3S (`40→80 Hz` AppSW). Both keep `1024²/512²` ASTC textures, `SHADER_F16`, and
in-shader Direct AgX tone mapping.

# AGENTS.md

Briefing for agents (and humans) working on `slidepark`. `CLAUDE.md` includes this file.

## Goal and art direction

`slidepark` is a first-person, playable walkthrough demo for the Relic engine. A defunct water
park was built through four abandoned buildings on a hillside:

observatory (hilltop, night, moonlight through the dome slit) -> slide -> flooded Victorian
greenhouse -> slide -> small Art Deco cinema -> slide -> brick tram depot in the valley -> tram
back up to the observatory.

The work is judged on screenshots of the scripted playthrough: they should read as photographs
of a real, atmospheric place. That means real-world scale, textured PBR surfaces (no flat
colours on large surfaces), baked bounce light, motivated light sources, haze and light shafts
where light enters, restrained grading, and frames that are neither blown out nor crushed.
`refs/` holds concept images as visual targets. The scene must be original; do not copy an
existing game or demo.

## Ownership

Several agents work in parallel, each in its own worktree. Stay inside your files.

| You own | Files you may change |
| --- | --- |
| a zone `<name>` (`observatory`, `greenhouse`, `cinema`, `depot`) | `src/zones/<name>.rs`, `assets/<name>/**`; if the file passes ~600 lines, add `src/zones/<name>/*.rs` submodules declared from your zone file |
| the links | `src/links/**`, `assets/links/**` |

Everything else is shared and read-only for you: `src/zone.rs`, `src/zones/mod.rs`,
`src/zones/stub.rs`, `src/assets*`, `src/bake*`, `src/look.rs`, `src/player.rs`, `src/script.rs`,
`src/game.rs`, `src/world.rs`, `src/render.rs`, `src/app/**`, `src/main.rs`, `Cargo.toml`,
`assets/shared/`. If you need a change there, say so in your report instead of making it.
Do not add crates. `cache/` and `out/` are git-ignored; never commit them.

## Layout

```text
src/zone.rs          the zone contract: Zone, Collider, Exit, Pose, Shot, BakeSpec, BakedLights
src/zones/           one file per building + the registry (mod.rs) + the placeholder room (stub.rs)
src/links/           rides between zones: rail + rider (rail.rs), tube builder (tube.rs),
                     hillside (hill.rs), the three slides (slides.rs), the tram (tram.rs)
src/assets.rs        texture loading, PBR material sets; assets/uv.rs metre-UV meshes;
                     assets/normal.rs normal map from a height map
src/bake.rs          lightmap + irradiance volume bake with a disk cache (bake/cache.rs)
src/look.rs          the shared post-processing look and its per-zone options
src/player.rs        capsule character controller; src/script.rs scripted input steps
src/game.rs          walk / enter slide / ride state machine, stepped by `Game::step(dt, &Input)`
src/world.rs         loads zones and links; src/render.rs the one render path
src/interact.rs      picking up, carrying, placing, using: `Play`, stepped by the game while walking;
                     interact/spec.rs what a zone declares (`Gameplay`: items, sockets, fixtures,
                     effects, gate), interact/kit.rs meshes for small props, interact/carry.rs the
                     hold spring, interact/runtime.rs loose-item physics and effect clocks
src/puzzle.rs        pure puzzle logic: steps, prerequisites, the session's solved exits
src/title.rs         the start moment: title camera, the glide to the spawn, the 3D logo
src/hud_state.rs     `HudState`, the plain data the HUD draws (filled by `Play` and the game)
src/zones/<zone>/puzzle.rs   each zone's puzzle and loose props, built after the bake
src/app/             window.rs (play), capture.rs (--shots, --playthrough), playthrough.rs
```

## Commands

```bash
cargo run --release                                   # play: all zones, draft bake
cargo run --release -- --zone cinema                  # play one zone only (fast start)
cargo run --release -- --shots out/shots --zone cinema        # that zone's named shots
cargo run --release -- --playthrough out/play --zone cinema   # that zone's script, numbered PNGs
cargo run --release -- --shots out/shots --link slide-cinema-depot
cargo run --release -- --playthrough out/play         # the whole route
cargo run --release -- --playthrough out/hud --hud   # the same, with the Rune HUD composited
cargo run --release -- --hud-tour out/tour --zone observatory  # every HUD element, then live labels, F1, Esc
cargo run --release -- --shots out/final --bake final # final-quality light (cached in cache/)
cargo test --release && cargo clippy --release --all-targets -- -D warnings
```

Flags: `--bake draft|final|off` (default `draft`), `--no-bake`, `--size WxH` (default
`1600x900`), `--auto-quit SECS` (window only). With `--zone`, the playthrough ends when the
player enters the slide mouth. Do not pipe the output through `head`: the process stops at the
closed pipe before it has written its images. Always look at the PNGs you produce.

## The zone contract

A zone file exports one function, already listed in `src/zones/mod.rs`:

```rust
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone>
```

It returns a `Zone` (`src/zone.rs`):

| Field | What you provide |
| --- | --- |
| `scene` | Your own `relic` `Scene`, in your own local coordinates (metres, `+Y` up). Start from `blank_scene(background)`, which switches off the engine's stylised defaults. |
| `colliders` | What the player walks on and bumps into: `Collider::floor`, `cuboid`, `aabb`, `cuboid_yaw`, `cylinder`, `for_node(&scene, node)` (boxes exactly, other shapes as triangle meshes), or `Collider::Mesh`. Collision is separate from rendering: nothing collides unless you list it. |
| `spawn`, `arrival` | `Pose` (feet position + yaw) where the game starts in the zone and where a ride delivers the player. `Pose::facing(position, target)`. Yaw `0` looks down `-Z`, positive turns left. |
| `exit` | `Exit::new(mouth_centre, direction_into_tube, floor_y)`: the slide mouth. Walking into the trigger box in front of it, or pressing E within `interact_radius`, starts the ride. Model the mouth yourself. |
| `shots` | Named still cameras for review: `Shot::new(name, eye, target).with_fov(deg)`. Give 4 to 8 that show the zone at its best. |
| `post` | `PostProcessConfig`, starting from `look::base()`: `.with_exposure(..)`, `look::with_shafts`, `look::with_wet_reflections`, `look::with_contact_shadows`, or any engine option (`with_bokeh`, `with_bloom`...). |
| `baked` | `BakedLights`: lights that exist only in the bake (see Lighting). |
| `bake` | `BakeSpec`: lightmap density, probe volume, which nodes stay probe-lit. |
| `script` | `Vec<Step>` for the playthrough: `Wait`, `LookAt`, `WalkTo`, `SprintTo`, `Shot(name)`, `Interact`, `Hold(seconds)`, `Drop`, `Throw`, `Flashlight`, `Jump`. The script drives the real player, so it walks around obstacles only if you route it. **Its last step must take the player into the slide**: `Step::WalkTo(zone.exit.trigger_center)`. A step that cannot complete times out and fails the run with its index. |
| `puzzle` | Optional `interact::PuzzleBuilder`: a closure run on the scene after the bake that adds the zone's puzzle props and returns its `Gameplay` (items to carry, sockets, fixtures, effects, the gate across the exit, the playthrough's `solve` steps, and for the first zone the title spot). It lives in `src/zones/<zone>/puzzle.rs`. The exit takes nobody until the puzzle is solved. `solve` runs before `script` in the playthrough and must end where `script` can start walking. |
| `animate` | Optional `Box<dyn FnMut(&mut Scene, f32)>` called once per rendered frame with game time (water UV scroll, flicker, drifting props). No allocation or file access in it. |

Worked example (the full one is `src/zones/observatory.rs`):

```rust
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut scene = blank_scene(0x05070c);
    scene.ambient_light = AmbientLight::new(0x8fa6c8, 0.5); // sky light: baked, then switched off
    scene.directional_light = DirectionalLight::new(sun_dir, 3.0).with_cast_shadow(true); // runtime

    // assets/<zone>/brick_albedo.jpg (+ _normal, _roughness, _ao, _height): one repeat = 1.2 m
    let brick = ctx.material(&mut scene, "brick", 1.2)?;
    let wall = scene.add(Mesh::new(Geometry::custom(uv::box_m(Vec3::new(8.0, 3.0, 0.4))), brick)
        .with_xyz(0.0, 1.5, -6.0));

    let mouth = Vec3::new(0.0, 1.4, -5.6);
    let mut zone = Zone::new(scene, Pose::new(Vec3::new(0.0, 0.0, 4.0), 0.0),
                             Exit::new(mouth, Vec3::NEG_Z, 0.0));
    zone.colliders = vec![Collider::floor(0.0, 0.0, 20.0, 20.0, 0.0)];
    zone.colliders.extend(Collider::for_node(&zone.scene, wall));
    zone.baked.points.push(PointLight::new(Vec3::new(2.0, 2.4, 0.0), 0xffb060, 3.0, 8.0));
    zone.bake = BakeSpec::default().with_volume(Vec3::new(-4.0, 0.3, -6.0), Vec3::new(4.0, 2.8, 6.0));
    zone.shots = vec![Shot::new("wide", Vec3::new(3.0, 1.7, 5.0), Vec3::new(0.0, 1.2, -4.0))];
    zone.post = look::with_shafts(look::base().with_exposure(1.2), 0.3, 0.03);
    zone.script = vec![Step::Wait(0.5), Step::Shot("start"),
                       Step::WalkTo(zone.exit.trigger_center)];
    Ok(zone)
}
```

The player is a capsule 0.3 m in radius and 1.75 m tall with the eye at 1.62 m. It walks at
2.8 m/s (5.2 sprinting), steps up 0.42 m, cannot climb slopes steeper than about 45 degrees, and
needs 0.7 m of clear width. Build stairs as real steps (rise up to 0.4 m) or as a ramp collider.

## Textures

Put files in `assets/<zone>/`. JPEG, PNG and WebP load. A material set is found by name and
suffix: `<name>_albedo` (required), `_normal` (DirectX style, green down), `_normalgl` (OpenGL
style, converted on load), `_roughness`, `_ao`, `_height`, `_emissive`.

- `ctx.material(&mut scene, "brick", tile_m)` builds the material; one repeat covers `tile_m`
  metres **on meshes whose UVs are in metres**. `ctx.shared_material` reads `assets/shared/`.
- Without a `_normal` file, the normal map is derived from `_height`. For your own strength:
  `ctx.assets.normal_from_height("zone/file.png", strength)` then `assets::register`.
- Metre-UV meshes are in `src/assets/uv.rs`: `box_m(size)`, `plane_m(w, d)`, `wall_m(w, h)`,
  `disc_m(radius, segments)`, `cylinder_m(radius, height, segments, arc, inward)`, and
  `box_project(&mut mesh_data, scale)` for any other mesh. Wrap them with `Geometry::custom(..)`.
  The engine's own `BoxGeometry`, `Plane` and so on map each face to `0..1`, so a texture
  stretches with the size of the face: use them only for untextured or small props.
- `ctx.texture(&mut scene, file, TexKind::Color | TexKind::Data)` loads one map (decals, emissive
  signs, cutout foliage: albedo alpha is the opacity).
- A missing or unreadable file is an error that names the path. Textures are cached, so a file
  used by ten materials is decoded once. Samplers repeat, with trilinear filtering, mipmaps and
  8x anisotropy. Keep textures at 1024 to 2048 px; a 2048 px RGBA map costs about 22 MB of GPU
  memory with its mipmaps.
- Record the source and licence of anything you did not generate in `assets/<zone>/SOURCES.md`.

## Lighting and baking

Every zone is baked when it loads: a lightmap atlas for the static meshes and an irradiance
volume for everything else. Results are cached in `cache/`, keyed by a hash of the geometry,
materials, lights and settings, so only a changed zone bakes again. Draft bakes take a second
or two and are blotchy; judge lighting on `--bake final` (about 10 s for the observatory
blockout; time grows with lightmap area).

There are two kinds of light:

- **Baked-only lights** go in `zone.baked` (`points`, `spots`, `rects`, `directionals`). They
  cost nothing at runtime and give soft traced shadows and bounce light, but no specular
  highlight, no light shafts and no shadow on moving things. Use them for most fixtures. With
  `--no-bake` they are added as runtime lights so the zone is still lit.
- **Runtime lights** are the ones you put in the `Scene`. They light and shadow in real time,
  and the bake adds only their bounced light. Use them for the one or two key lights that need
  crisp shadows, highlights or shafts (the moon, a projector beam, a sun through glass).

Sky light (`scene.ambient_light`, `scene.hemisphere_light`) is baked with occlusion and then
switched off, so set it to the sky you want through the openings. Emissive materials light
their surroundings in the bake. An environment map is never baked; it only gives reflections
and the background.

`BakeSpec`: `texels_per_unit` (default 16 per metre; 8 to 12 is enough for large plain
surfaces), `volume` (the box the player can be in; set it explicitly, a little inside the
walls), `probe_spacing` (default 1.25 m), `probe_lit` (nodes that should take probe light
instead of a lightmap: small, thin or detailed props, anything that moves), and
`fog_takes_probe_light` (fog darkens in dark corners; on by default).

Baker limits (from `relic-core/src/bake.rs`):

- Diffuse light only. No baked reflections, no caustics, no light through glass colour: a mesh
  with `opacity < 0.5`, `transmission > 0.5` or additive blending lets light through untinted,
  anything else blocks it fully.
- Only visible, shadow-casting `Mesh` nodes occlude. `InstancedMesh`, `BatchedMesh` and LOD
  nodes neither occlude nor receive a lightmap; they are lit by the irradiance volume.
- The back of a single-sided surface is black. Give walls thickness or face them correctly.
- Baking replaces each receiving mesh's geometry with an unwrapped copy, which breaks automatic
  instancing of identical meshes. Put repeated props in `probe_lit` or use `InstancedMesh`.
- The atlas is 8-bit and clips at 8x white; keep baked light intensities moderate and raise
  exposure instead. One atlas per zone, up to 2048 px in the final preset: if the zone's lit
  area times `texels_per_unit` squared exceeds it, the density is reduced for you.
- The irradiance volume has no visibility test: a probe inside a wall or prop leaks darkness,
  and light leaks through thin walls between probes. Keep the volume inside the room.
- A runtime light's direct light is removed from the bake by subtraction, which leaves a little
  noise where that light is strong. Do not make a light both baked and runtime.

## Engine facts and limits

The engine source for the pinned revision is under `~/.cargo/git/checkouts/relic-*/046a8ac`
(`README.md`, `ARCHITECTURE.md`, `crates/*/README.md`, `examples/`). Read it; do not guess API
names. The engine cannot be changed.

- **Mesh size:** indices are `u16`, so at most 65,535 vertices per mesh. Split larger meshes.
- **Lights:** up to 128 runtime lights per scene, but only 16 shadow-map tiles in one 4096 px
  atlas: a spot or plain directional light takes 1, a point light 6, a cascaded sun up to 4.
  Rect area lights cast no runtime shadow. Budget two or three shadow-casting lights per zone
  (the player's flashlight takes one tile when it is on).
- **Shadow casters need front faces toward the light.** The shadow pass culls back faces even on
  double-sided materials (cutout materials excepted). A room shell made of inward-facing
  surfaces casts no runtime shadow and the room fills with sun: add an outward-facing skin or
  build walls as boxes. See the dome in `src/zones/observatory.rs`.
- **Light shafts** need a runtime shadow-casting directional or spot light, at most 4 of them.
  Looking at open sky through an opening, shafts add up to a bright veil; keep intensity low.
- **Materials:** albedo (alpha is opacity or cutout), normal, roughness (green channel), AO (red
  channel) and emissive maps. No metallic map: `metallic` is one number per material. All maps
  of a material share one sampler and one `uv_scale`. Emissive is a colour times a strength.
- **Transmission** (glass, plastic, water) refracts a blurred copy of the opaque scene only.
  Transmissive and transparent meshes do not appear through each other, so two panes in a row
  show only what is opaque behind them. Dirty glass is better done as a mostly opaque,
  alpha-blended material with a grime texture.
- **Reflectors** (planar mirrors) render the scene again: at most 4, and each costs a scene
  pass. Use one for a hero water surface at most. **SSR** (`look::with_wet_reflections`) is
  cheaper but ignores roughness and normal maps on the receiver and reflects only what is on
  screen.
- **Instancing:** use `InstancedMesh` for many copies of one mesh (leaves, rivets, seats,
  bricks). Each plain `Mesh` is a draw call.
- **Post chain:** AgX tone mapping, bloom, SSAO, SMAA, film grain, vignette; per zone: exposure,
  light shafts, SSR, contact shadows, depth of field. There is no temporal anti-aliasing, so
  thin geometry and sharp normal-map highlights shimmer: keep wires and rails thicker than
  1 cm and avoid very high normal strength on glossy surfaces.
- **Fog** is linear distance fog with one colour; with probe light on, it is multiplied by the
  baked light around it.
- **Defaults to avoid:** `Scene::new()` has a studio key light, ambient light, fake studio
  reflections and a bevel highlight on boxes. `blank_scene` removes them; do not use
  `Scene::new()` directly.
- **Budgets** (60 fps at 1600x900 on an Apple M-series laptop): under 400 draw calls and
  1.5 million triangles in view, at most 3 shadow-casting lights, at most 1 reflector, under
  300 MB of textures per zone. `--playthrough` prints draws and triangles for every screenshot.
  No file access, mesh building or texture creation after `build` returns.

## Links

`src/links/` is owned by one agent. A link is its own `Scene` in "hill space" (shared site
coordinates in `hill.rs`), a `Rail` sampled from a curve, and a `RideSpec` (`slide` or `tram`).
`tube::add_tube(&mut scene, &rail, &TubeStyle)` builds the translucent sections, steel hoops,
water film and the dark sleeves at both ends. Nothing fades: `links/seam.rs` builds the same
hidden bend of tube into the zone and the link and swaps the scenes inside it (a slide), or swaps
them while an identical door leaf fills the view (the tram). A zone describes the tube or door
its ride uses with `Zone::way_out` / `Zone::way_in`; `cargo run --release -- --seams out/seams`
measures every swap. Keep the first and last 6 m of every rail enclosed.
`LINKS[i]` leaves `ZONES[i]` and arrives at `ZONES[(i + 1) % 4]`. `Link::marks` name the ride
progress values at which the playthrough takes a screenshot.

## Definition of done for a zone

- `cargo build --release`, `cargo test --release` and
  `cargo clippy --release --all-targets -- -D warnings` pass; no `unsafe`, no `unwrap` outside
  tests. `cargo test` includes a full-route playthrough, so it fails if your script gets stuck.
- `--playthrough out/play --zone <name>` finishes without warnings, and you have looked at
  every PNG from it and from `--shots`, at `--bake final`.
- Every large surface has a textured material at real-world scale. No frame is blown out or
  crushed, no light leaks, no z-fighting, no floating props, no visible end of the world
  through a window.
- The player can walk from `spawn` and from `arrival` to the slide mouth, cannot leave the
  zone or get stuck, and cannot see outside the built set from anywhere reachable.
- The windowed game holds 60 fps in the zone (`cargo run --release -- --zone <name>`; the
  title bar shows fps and draw calls).
- Only your own files changed. Rust files stay under about 600 lines.

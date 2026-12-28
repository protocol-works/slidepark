# Zones

The four buildings in route order, the four rooms under the hill, the four rooms of 1936, and how to build one. Commands run from the repository root.
How zones fit into the game is in [ARCHITECTURE.md](../../ARCHITECTURE.md#zones-and-the-zone-contract).

```bash
cargo run --release -- --zone cinema                            # play one building only
cargo run --release -- --shots out/shots --zone cinema          # its named shots
cargo run --release -- --playthrough out/play --zone cinema     # its puzzle and walk, numbered PNGs
cargo run --release -- --shots out/final --zone cinema --bake final   # the same at final light
```

With `--zone`, the playthrough ends when the player enters the slide mouth.

## The buildings

| `--zone` | The building | Its puzzle |
| --- | --- | --- |
| `observatory` | A round stone tower room under a riveted slit dome on the hilltop, with a brass refractor on its pier and the observer's desk. The sunset comes in through the slit. The game opens here, on the title. | The slide's water valve has lost its handwheel. Find it by the chart crate, fit it on the valve beside the slide mouth and turn it: the water runs and the barrier lifts. |
| `greenhouse` | A flooded Victorian palm house, ankle deep in still water. The coral slide comes in through a broken roof panel and ends in a tiled splash pool. | The timber flume that feeds the teal slide has lost two of its three sections. They are painted the slide's blue and lie on the way to it: lay them on the trestles beside the slide mouth and pull the sluice lever: water runs and the chain across the mouth drops. |
| `cinema` | A small Art Deco auditorium, its projector still running. The player arrives on a crash mat on the stage and leaves by the coral slide in the side exit. | The side exit's shutter is interlocked with the projector, which has no film. Carry the reel to the film hoist at the back of the stalls and send it up: the picture comes on and the shutter rolls up. |
| `depot` | A long brick tram shed at golden hour. The player arrives in a run-out trough at the far end and leaves by boarding the tram. | The tram has no power: the main fuse is on the foreman's desk. Fit it in the switchboard behind the car and throw the knife switch: the lamps come on and the gate across the platform folds back. |

## The rooms under the hill

The second lap. The game never says why they are there. Each puzzle has one fact that only the
goggles show, and today's room looks the same whatever that fact is: a test in each zone holds it
to that.

| `--zone` | The room | Its puzzle |
| --- | --- | --- |
| `hall` | A low concrete basement with nine slide mouths under a stained ceiling. Its air has a surface, and where that is makes another room of it at each of the player's four visits (`hall/level.rs`): at hip height, with rings and chairs afloat on it; over a floor that is one still mirror; overhead, the whole hall full; and gone, with a tide mark and silt. A tenth slide comes out of the ceiling and curls once over the basin. Every time one more pair of shoes stands waiting, and the counter by the staff door lets in somebody who can only be heard and seen by their wet feet (`hall/visitor.rs`). | Choose the right one of the nine: the mouth the water runs from, then the one the rings lead to. The third time nothing tells them apart until the goggles show eight of them chained off, and the fourth time today's board names a number that only the mouths of 1988 carry. A wrong mouth leads round and back; after two, the lamp over the right one burns brighter. |
| `whale` | Phase Two of the park, never finished: a hall of bare blockwork with a dry river across its floor and the sea over its skylights. The whale that was to hang from its roof swims slow laps round the rafters instead, still strapped in its packing. | The slide's pipe run has three gaps, and five lengths of pipe are about. Which belongs where shows only in the finished run of 1988, by colour and by name. One of the three is out of reach: the whale has it on the pallet strapped under her. What is today the site hooter was a target in 1988, which says what it is for: hit it, and she comes down to the deck and lies there until the length has been lifted off. Bolt the three up, open the valve, and the water runs gap by gap to the slide. |
| `cistern` | A brick reservoir far older than the park, vault after vault into the dark. The water lies on the ceiling with the rowing boats afloat on it, keels to the sky, and what the player lets go of falls up. | The exit gate's winding gear has lost its handwheel, which lies in a boat overhead. Two gauges set the water level; the boatman's tags that say where they belong hang there only in 1988. With both right the water comes down within reach. Fit the wheel and wind up the gate. |
| `deep-end` | Swimming baths in cream and sea-green tile under a glass vault with the sea outside it. A pool is set in a wall, a terrace hangs from the ceiling, and a rowing boat and a swan stand in the tiles with their ripples. | Follow the blue lane to its four marks, whose depths can be read only in 1988, and set the four valves to them. The sluice then empties the long pool, and the gates over the slide at its bottom swing open. |

Each building lives in `src/zones/<name>.rs` (with submodules in `src/zones/<name>/`, its puzzle
in `puzzle.rs`) and `assets/<name>/`. The registry in `src/zones/mod.rs` lists them in route
order. The rides between them are in the [links guide](../links/README.md).

## The rooms of 1936

The third lap. What the goggles show here is the set of a film, in black and white, and things can be
carried from one year to the other. The rules are in the header of `src/interact/film.rs`. The room
shows every step somewhere before it is needed, and its headless guests look at whatever matters next.

| `--zone` | The room | Its puzzle |
| --- | --- | --- |
| `house` | The Picture House: the cinema again, with an audience that grows at every visit. | First the beach ball gives the sandbags on the shutter's rope their weight and the painted door its colour. Each later visit begins with the reel, which goes up in the hoist. Then a door has to be fetched out of the film, an audience in front of it given something to pass along, and at the last visit the evening takes its course. |
| `pier` | The Pier: a film studio with a dry tank, and in 1936 a sea of plywood under a moon on a wire. | Something of today's makes the painted water wet. The ball's colour lights the lighthouse, and the grey ball changes places with the moon. Carried up the lighthouse, the moon brings the sea along, and with it the boat to the seam in the sky. |
| `hotel` | The Hotel: a set round one tall stairwell, a ruin today, in which every room of 1936 has a down of its own. | A coconut planted in 1936 is a palm to be climbed today. The doors of the rooms are set by levers, and then colour gives the piano its weight. |
| `miniature` | The Miniature: a loft with the park as a model on its table, and outside the window the same park twenty times as big. | A ball dropped into the model lands outside as well; tilt the table, and it frees the tram. The tram brings a cartwheel, which is the image of the tiny cinema's reel, and a can of colour for the hills. |

## The rooms next door

The last lap. The goggles show the world next door, in full colour. What stands still there holds, and
whatever is picked up goes on falling the way things fell where it was picked up.

| `--zone` | The room | Its puzzle |
| --- | --- | --- |
| `terminus` | The tram's last stop, on a cloud: cobbles, a waiting room, three arches with a model of a room in each, and the same place once more upside down overhead. It is the hub of the lap and grows with every constellation lit (`--late 0..3`), from a lantern to a hall of leaded glass. | First pull down what the trolley pole has caught, and with it on swim up to the slide, whose basket a thing that floats there lifts. Then a stair leaps up and falls apart again: stop it while it is whole, and hang the two steps it lacks between the others, past guests who stopped with whatever they had in the air. Then somebody up the tower waters a plant that stands on the wall, on a lid, and beside it a holder hangs from a crane; with the diamond on, all that hangs free points there. On the last night everybody queues at a clock that is shut; it goes by three things it can hear, and the crowd knows which. |
| `deep-sky` | Pieces of the park's lawns hang in a moonlit night over a sea of cloud, and a whale of sixty-two metres hangs over them, drawn in stars. With the stone it is the sea: the clouds are jellyfish, the shooting stars are fish, and she is alive, glass with gilded ribs and a galaxy in her. In the night one leaps and is thrown back by the clouds; in the sea one swims. Whoever falls off is caught by the great cloud and thrown back onto an island. | Three of her stars are missing, each from a socket that is open on one side only: under her belly, on her back, and at her eye. A thing keeps the weight of the world it was last picked up in, so a star taken in the sea falls up at night, and one taken at night falls down. One lies in the sunken pedal boat, one burns on a lamp post in place of its lantern, and one falls past every six seconds, slow enough to take only in the sea. When she has all three she fills with stars from her eye to her flukes, swims once round the hill with whoever stands on her back, comes to the jetty and opens her mouth. |
| `yous` | A white bathhouse as high as it is wide, with a ball of water hanging in the middle of it. Three of the player have a floor each: the pink one the floor, the green one the wall to its left, the blue one the ceiling. The view never turns: while the lids are shut the building does, and with it goes everything that moves. The same room is to be seen again and again through its arches. | Everybody has the same 45 seconds, which begin when one steps out of the cabin. Switching the goggles is the next one's turn, and whoever was there before does it all again beside them. So is the end of the 45 seconds, on a clock as high as the wall. Of everybody's attempts the one that did most stays. Pink throws a ball into the ball of water, winds the wheel that lifts green's shutter and stands on a plate. Green rides a jet up into the water, takes the ball out, which now falls green's way, and lays it in the bowl behind the shutter: that lets blue's bridge down. When all three stand on their plates at once, the iris opens. |
| `cutting` | The Cutting Room: the inside of a film reel, and in its gate a corner of the pool in three parts, each with a time of its own. | A wheel for each part turns its time, and what stands still bears the player. The key of the chain before the slide is there only at a moment when the slide is dry: take it out of the air, wind the water back, climb the splash and what the gust took along, and unlock it. With the diamond on time runs back, and lifts whoever stands where water has fallen in, or on the airbed that the gust laid down on the pool. |

The state of the Deep Sky is in `deep_sky/state/`: `air.rs` how the player flies, bounces and is caught, `thing.rs`
the stars and other things to throw, `show.rs` what she does at the end, `hull.rs` her as something to stand on and
knock against, `ride.rs` who rides on her back. What it looks like is in
`deep_sky/looks/`.

The Other Yous keep nothing but what was done (`src/echo.rs`: where somebody was in every beat, and what their hands
did). What comes of it is worked out again in every attempt by `yous/bath.rs`, which knows only the room's own
coordinates; `yous/plan.rs` turns those into three copies, one for whoever's turn it is, that differ only in where they are and which way is
up; `yous/state.rs` says whose turn it is, and `yous/state/turns.rs` how one ends and which attempt stays.

## Building a zone

A zone file exports one function, listed in `src/zones/mod.rs`, that returns a `Zone`. The
fields are described in [ARCHITECTURE.md](../../ARCHITECTURE.md#zones-and-the-zone-contract) and
in the rustdoc of `src/zone.rs`; the full example is `src/zones/observatory.rs`.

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
                       Step::WalkTo(mouth + Vec3::new(0.0, 0.0, 0.7))];
    Ok(zone)
}
```

- **Colliders:** `Collider::floor`, `cuboid`, `aabb`, `cuboid_yaw`, `cylinder`,
  `for_node(&scene, node)` (boxes exactly, other shapes as triangle meshes) or `Collider::Mesh`.
  Nothing collides unless it is listed.
- **Poses:** `Pose::new(feet, yaw)` or `Pose::facing(position, target)`.
- **Exit:** `Exit::new(mouth_centre, direction_into_tube, floor_y)`. Walking into the trigger box
  in front of it, or pressing E within its interact radius, starts the ride once the puzzle is
  solved. Model the mouth yourself.
- **Shots:** `Shot::new(name, eye, target).with_fov(deg)`, a handful that show the zone at its
  best.
- **Script:** `Wait`, `LookAt`, `WalkTo`, `SprintTo`, `Shot(name)`, `Interact`, `Hold(seconds)`,
  `Wind { turns, seconds }` (a wheel by hand, anticlockwise if positive), `Drop`, `Throw`, `Flashlight`,
  `Goggles`, `Film`, `Jump`. It drives the real player, so route it around obstacles. Its
  last step must take the player into the slide: a `Step::WalkTo` the trigger of one of
  `zone.exits`. `Film` asks for a strip of key frames, which `--film` writes. A step that cannot
  complete times out and fails the run with its index.
- **Puzzle:** an optional `interact::PuzzleBuilder` in `src/zones/<zone>/puzzle.rs`, run on the
  scene after the bake. It adds the puzzle props and returns the `Gameplay`: items, sockets,
  fixtures, effects, the gate across the exit, the playthrough's `solve` steps, and for the
  first zone the title spot. `solve` runs before `script` and must end where `script` can
  start walking.
- **Animate:** an optional closure called once per rendered frame with game time (water UV
  scroll, flicker, drifting props). It must not allocate or touch files.

The player is a capsule 0.3 m in radius and 1.75 m tall with the eye at 1.62 m. It walks at
2.8 m/s (5.2 running), steps up 0.42 m, cannot climb slopes steeper than about 45 degrees, and
needs 0.7 m of clear width. Build stairs as real steps (rise up to 0.4 m) or as a ramp collider.

### Textures

Files go in `assets/<zone>/`; JPEG, PNG and WebP load. A material set is found by name and
suffix: `<name>_albedo` (required), `_normal` (DirectX style, green down), `_normalgl` (OpenGL
style, converted on load), `_roughness`, `_ao`, `_height`, `_emissive`.

- `ctx.material(&mut scene, "brick", tile_m)` builds the material; one repeat covers `tile_m`
  metres on meshes whose UVs are in metres. `ctx.shared_material` reads `assets/shared/`.
- `ctx.material_with(&mut scene, "brick", tile_m, surface)` adds surface detail for close
  views (`src/assets/detail.rs`): `Surface::grain(Grain::Stone, metres, albedo, normal)` tiles a
  shared grain over the material at its own scale, to hide the texture's repeat and add grain,
  and `.with_relief(depth_m)` recesses joints by parallax occlusion from the set's `_height`
  map (an integrated normal map will do: `scripts/height-from-normal.py`). Use relief only
  where there is real relief (mortar, grout, setts) and keep it to millimetres or a centimetre
  or two. Neither changes the bake.
- Without a `_normal` file, the normal map is derived from `_height`. For your own strength:
  `ctx.assets.normal_from_height("zone/file.png", strength)` then `assets::register`.
- Metre-UV meshes are in `src/assets/uv.rs`: `box_m`, `plane_m`, `wall_m`, `disc_m`,
  `cylinder_m`, and `box_project` for any other mesh. Wrap them with `Geometry::custom(..)`.
  Relic's own `BoxGeometry`, `Plane` and so on map each face to `0..1`, so a texture stretches
  with the face: use them only for untextured or small props.
- `ctx.texture(&mut scene, file, TexKind::Color | TexKind::Data)` loads one map (decals,
  emissive signs, cutout foliage: albedo alpha is the opacity).
- A missing or unreadable file is an error that names the path. Textures are cached, so a file
  used by several materials is decoded once. Keep textures at 1024 to 2048 px.
- Record where every file came from in `assets/<zone>/SOURCES.md`.

### Lights

There are two kinds of light (see
[ARCHITECTURE.md](../../ARCHITECTURE.md#loading-baking-and-caches) for how the bake works):

- **Baked-only lights** go in `zone.baked` (`points`, `spots`, `rects`, `directionals`). They
  cost nothing at runtime and give soft traced shadows and bounce light, but no specular
  highlight, no light shafts and no shadow on moving things. Use them for most fixtures.
- **Runtime lights** are the ones in the `Scene`. Use them for the one or two key lights that
  need crisp shadows, highlights or shafts (the sun through the slit, a projector beam).

Sky light (`scene.ambient_light`, `scene.hemisphere_light`) is baked with occlusion and then
switched off, so set it to the sky you want through the openings. Judge lighting on
`--bake final`; the draft bake is blotchy.

`BakeSpec`: `texels_per_unit` (default 16 per metre; 8 to 12 is enough for large plain
surfaces), `volume` (the box the player can be in; set it explicitly, a little inside the
walls), `probe_spacing` (default 1.25 m), `probe_lit` (nodes that take probe light instead of a
lightmap: small, thin or detailed props, anything that moves), and `fog_takes_probe_light`
(fog darkens in dark corners; on by default).

### Limits of the baker

- Diffuse light only: no baked reflections, no caustics, no coloured light through glass. A mesh
  with `opacity < 0.5`, `transmission > 0.5` or additive blending lets light through untinted;
  anything else blocks it fully.
- Only visible, shadow-casting `Mesh` nodes occlude. `InstancedMesh`, `BatchedMesh` and LOD
  nodes neither occlude nor receive a lightmap; the irradiance volume lights them.
- The back of a single-sided surface is black. Give walls thickness or face them correctly.
- Baking gives each receiving mesh an unwrapped copy of its geometry, which breaks automatic
  instancing of identical meshes. Put repeated props in `probe_lit` or use `InstancedMesh`.
- The atlas is 8-bit and clips at 8x white: keep baked lights moderate and raise exposure
  instead. One atlas per zone; if the lit area is too large for it, the density is reduced.
- The irradiance volume has no visibility test: a probe inside a wall leaks darkness, and light
  leaks through thin walls between probes. Keep the volume inside the room.
- A runtime light's direct light is removed from the bake by subtraction, which leaves a little
  noise where it is strong. Do not make a light both baked and runtime.

### Limits of the engine

These hold for the Relic revision pinned in `Cargo.toml`; its `README.md`, `ARCHITECTURE.md`
and crate guides are in cargo's git checkout of `relic`. Read them rather than guessing API names.

- **Mesh size:** indices are `u16`, so at most 65,535 vertices per mesh. Split larger meshes.
- **Shadows:** 16 shadow-map tiles in one atlas: a spot or plain directional light takes 1, a
  point light 6, a cascaded sun up to 4. Rect area lights cast no runtime shadow. The player's
  flashlight takes one tile when it is on.
- **Shadow casters need front faces toward the light.** The shadow pass culls back faces even
  on double-sided materials (cutout materials excepted). A room shell of inward-facing surfaces
  casts no runtime shadow: add an outward-facing skin or build walls as boxes. See the dome in
  `src/zones/observatory/`.
- **Light shafts** need a runtime shadow-casting directional or spot light, at most 4 of them.
  Looking at open sky through an opening, shafts add up to a bright veil; keep intensity low.
- **Materials:** albedo (alpha is opacity or cutout), normal, roughness (green channel), AO (red
  channel) and emissive maps. `metallic` is one number per material. All maps of a material
  share one sampler and one `uv_scale`.
- **Transmission** (glass, plastic, water) refracts a blurred copy of the opaque scene only, so
  two panes in a row show only what is opaque behind them. Dirty glass works better as a mostly
  opaque, alpha-blended material with a grime texture.
- **Reflectors** (planar mirrors) render the scene again; use one for a hero water surface at
  most. Screen-space reflections (`look::with_wet_reflections`) are cheaper but ignore the
  receiver's roughness and normal maps and reflect only what is on screen.
- **Instancing:** use `InstancedMesh` for many copies of one mesh. Each plain `Mesh` is a draw
  call.
- **No temporal anti-aliasing:** thin geometry and sharp normal-map highlights shimmer. Keep
  wires and rails thicker than 1 cm and avoid strong normal maps on glossy surfaces.
- **Fog** is linear distance fog with one colour; with probe light on, it is multiplied by the
  baked light around it.

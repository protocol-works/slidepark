# Architecture

How slidepark works in code today: the parts of the game, the conventions they share, one frame,
and how it is tested. The engine itself is documented in the
[Relic repository](https://github.com/protocol-works/relic); this document covers only what
slidepark builds on top of it.

## Layout and dependencies

slidepark is one binary crate. Relic is a git dependency pinned to one commit in `Cargo.toml`,
and Rune is pinned to the revision Relic uses. Both draw with Rune's graphics layer (`rune-gpu`,
which Relic hands on as `relic::wgpu`), so the game, the engine and the HUD share one GPU device.

```mermaid
flowchart LR
    zones["src/zones<br/>four buildings, four rooms<br/>under the hill, four of 1936"]
    links["src/links<br/>slides, tram, hillside"]
    world["world + bake<br/>load, light, join"]
    game["game<br/>player, interact, puzzle, title"]
    app["app<br/>window, captures, seams"]
    hud["hud<br/>Rune view"]
    audio["audio<br/>kira"]
    zones --> world
    links --> world
    world --> game
    game --> app
    game --> hud
    game --> audio
    hud --> app
    audio --> app
```

| Part | Owns |
| --- | --- |
| `src/zone.rs`, `src/zones/` | The zone contract, the four buildings, the four rooms under the hill and the four rooms of 1936, each in its own file and asset folder ([guide](src/zones/README.md)) |
| `src/links/` | The rides: rails, the tube builder, the shared hillside, the seams where a ride meets a building ([guide](src/links/README.md)) |
| `src/world.rs`, `src/bake.rs` | Loading: build every scene, bake or load its light, add the puzzle props, join the rides to the buildings |
| `src/game.rs`, `src/player.rs`, `src/interact.rs`, `src/puzzle.rs`, `src/title.rs` | The game state and everything it steps |
| `src/route.rs`, `src/goggles.rs` | Where each way out leads at this point of the story, and the then-and-now goggles |
| `src/film.rs`, `src/film/` | The black-and-white film of 1936: its shader, and `film::Stock`, which makes every renderer that draws the park |
| `src/sea.rs` | The sea that the rooms under the hill have for a sky |
| `src/assets.rs`, `src/look.rs`, `src/render.rs` | Textures and materials, the shared post-processing look, the headless render path |
| `src/hud_state.rs`, `src/hud/` | What the HUD shows, as plain data, and the Rune view that draws it |
| `src/narrator.rs`, `src/narrator/` | The inner voice: what it can say, and when it does |
| `src/audio.rs`, `src/audio/` | Sound, which watches the game |
| `src/app/` | The ways to run it: the window, the headless captures, the seam measurements, the browser's loading screen (`app/boot`) and the web export |
| `src/quality.rs` | Render quality presets, device detection and the governor |
| `src/files.rs`, `src/clock.rs`, `src/web.rs` | What differs between the window and the browser: where files come from, the clock, the page's downloader |
| `src/script.rs`, `src/app/playthrough.rs` | The scripted playthrough |

Game logic (`game`, `player`, `interact`, `puzzle`, `title`, `script`, `hud_state`, the audio
director) uses no GPU and no UI types, so it is tested directly.

## Conventions

- **Units and axes:** metres, `+Y` up. Each zone has its own local coordinates. The links share
  "hill space", the site's coordinates, defined in `src/links/hill.rs`.
- **Yaw:** `0` looks down `-Z`, positive turns left. Angles in code are radians unless a name
  says degrees (field of view, slide headings in `slides/course.rs`).
- **Time:** everything that moves is stepped with an explicit `dt`. Nothing reads a clock or a
  global random source; noise comes from deterministic hashes.
- **Colour:** linear RGB for lighting. `0xRRGGBB` literals are sRGB and decoded by Relic.
- **Scenes:** every scene starts from `blank_scene`, which turns off Relic's studio defaults
  (key light, ambient light, studio reflections, box bevels).

## The game

`Game::step(dt, &Input)` advances everything by one fixed tick. The window runs it at 120 ticks
a second; the headless captures and tests run the same type. `Game` is a state machine over
`Mode`:

- `Walk`: on foot in a zone, with the player controller and interaction.
- `Enter`: getting into the slide, or stepping up to the tram door; the camera is on rails,
  still in the zone.
- `Ride`: carried along a link's rail by a `Rider`.
- `Settle` and `Rise`: walking from the tram's door to the seat, and back.
- `Alight`: coming out of a slide and standing up, or stepping in through the tram's door.

The player is a capsule moved by collide-and-slide against the zone's static colliders, with
gravity, jumping, stepping up ledges and snapping down stairs (`player.rs`). `Player::step` is a
pure function of the previous state, the input and `dt`.

Where a way out leads is not the zone's business but the story's. `Route` (`route.rs`) is `Park`
on the first lap, when every way out leads where the park's map says, and `Astray` from the moment
the tram has gone round: the observatory's slide then leads to the Landing Hall, whose nine mouths
lead on only to whoever picks the right one. `Hunt` holds how many were found and draws the next
right mouth from a hash, so the same game replays exactly. Four right picks lead through three rooms
and back to the park.

The goggles (`goggles.rs`) are found at the start of the second lap and are a switch from then on.
They change what is drawn, never what is solid: each zone lists what to show `Then` and `Now`, and
the picture goes through the engine's television effect, turned up by the zone's `then_gain` where the
room is dark. A wall or a tube that was once freshly painted is a twin of today's mesh in another
material (`interact::kit::swap`), made after the bake, so both share one lightmap. Where such a mesh
stands in a slide, the ride hides it and its twin while the rider is inside, and the effects leave
alone whatever a ride hides.

The third lap is `Route::Summer`, which counts the reels brought back. It begins with the lens that
falls into the greenhouse's pool, and from then on the goggles show 1936 (`Viewer::Film`) in place of
1988. Here the goggles do change what is solid. A room of this lap has a `FilmSet` as data in its
`Gameplay` and a `Machine` of its own (`interact/film.rs`, whose header has the rules); the shared state
of the two years, which thing is in which, where the colour is and what it reaches, is in
`interact/film/state.rs`. The grey itself is a shader of the game's (`src/film/film.wgsl`), which the
engine calls as a colour hook wherever it draws something: every surface is graded in its place,
except in up to eight round patches of colour, so it needs no post-processing and works in a headset.
`game/film.rs` gives a scene its film for the frame, with `film::Filmed::set_film`; how hard the film
is a zone says with `film_contrast`. A renderer without the shader would show 1936 in colour and say
nothing, so whatever draws the park is made by `film::Stock` (viewports, the bridge to Rune, the
headset's renderer), and a test fails for one that is not. What post-processing adds is not graded:
the shafts of light take the colour of their lamps, which a room makes white for the film, and the
flares of the lens are off in it (`Goggles::film`).

The last lap is `Route::Late`, which counts the constellations lit. When the last reel has been shown
the picture closes, and `Game::lights_up` opens it again on the same house today, whose door leads to the
depot and the late tram. The tram's last stop, Terminus, has four ways out that are one mouth, moved and
turned, so every ride can be laid at all of them, and `Route::opens` says which of them is open. It is
entered by the tram's door (`Zone::door_in`) and by slides (`Zone::way_in`). A zone closes the picture
for good by raising `Acts::curtain`: on this lap that is the end of the game. What the goggles show in a
room is `Route::views`, a list the switch goes through: 1936 and 1988 in the depot, and from Terminus on
the world next door, in full colour, once the room has given the diamond (`Acts::diamond`). A thing in
these rooms may weigh anything and fall to any wall (`Acts::fall`, `interact/fall.rs`), and so may the
player stand (`Acts::footing`) or swim. What is there in whatever year is on show, held or not, is named in
`Acts::follows`. Terminus is built twice (`zones/terminus/double.rs`): everything that stands still has a
copy overhead that shares its meshes, so whatever is added to it is there as well. `Terminus::seen` is the
state its pictures are drawn from: on the last visit it is that of the first one while the diamond is on,
and on the second its one clock stands still. In The Other Yous nothing turns the view: a turn ends behind
shut lids (`Acts::blinks`, `Acts::put`), and the room stands on another of its walls when they open.

The end of the second lap is one clock (`game/ending.rs`), started by the first look through the
goggles at home. What goes over the greenhouse, what is heard of it, when the HUD keeps out of the
way and when the last card comes are all read off it, so the game ends whatever is done with the
goggles in the meantime.

The title is a small state machine of its own (`title.rs`): the game opens on a slow drift
around a 3D logo over the observatory's telescope, lit by its own lamp, and on Enter the camera
glides to the player's eyes in one eased move while the logo lifts away.

## Zones and the zone contract

A zone is one building. Its `build` function returns a `Zone` (`src/zone.rs`):

| Field | What it holds |
| --- | --- |
| `scene` | The building's own Relic `Scene`, in its own local coordinates |
| `colliders` | What the player walks on and bumps into. Collision is separate from rendering |
| `spawn`, `arrival` | Where the game starts in the zone, and where a ride delivers the player |
| `exits` | The slide mouths: for each a trigger box in front of it, and an interact radius |
| `ways_out`, `way_in` | The tubes, doors or openings its rides use, so the links can join them seamlessly |
| `shots` | Named still cameras for review |
| `post` | The zone's post-processing, starting from `look::base()` |
| `baked`, `bake` | Lights that exist only in the bake, and how the bake is laid out |
| `script` | The playthrough's walk from the end of the puzzle to the slide |
| `revisit` | The walk of a visit on the second lap, for a zone that is different then |
| `animate` | An optional per-frame closure for water, flicker and drifting props |
| `puzzle`, `gameplay` | The puzzle builder run after the bake, and the `Gameplay` it returns |

The zone registry (`src/zones/mod.rs`) lists the buildings in route order, then the rooms under the
hill. Each entry of `LINKS` names the zones it joins. The [zones guide](src/zones/README.md) has the
buildings, a worked example and the authoring rules.

## Links and seamless scene changes

A link is its own scene in hill space: the hillside, the sky, the trees and the buildings seen
from outside, a `Rail` sampled from a curve, and a `RideSpec` (a slide or the tram). The picture
never cuts and never fades. Zones and links are exchanged between two frames, at a moment when
both scenes show the same thing:

- **Slides:** the same bend of enclosed tube is built into the zone and the link, in the same
  pose relative to the rider (`links/join.rs`). Inside it only the tube's lining and water are
  visible, and both are drawn by shaders that take nothing from the scene around them, so the
  two scenes give the same picture. A slide's rail runs from the mouth in one room to the lip in
  the next.
- **Openings:** where a ride begins in the open the room shows the ride's own scene in the opening, filmed from
  the eye (`portal/hole.rs`, `game/open.rs`), and in that plane the two are exchanged. Where one ends in the open
  both scenes have the same things in the same places.
- **Tram:** the same unlit door leaf hangs in the car and in the building (`links/door.rs`).
  While the shut leaf fills the view the scene is changed, then the leaf slides open on the new
  one.

`--seams` plays every ride with no input and measures each change: the old scene against the new
one from the same eye at the same instant, and the frames either side of the change against the
same difference a tick earlier. The [links guide](src/links/README.md) lists the rides.

## Loading, baking and caches

`World::load` builds every zone and link, then for each scene:

1. bakes its light, or loads the bake from `cache/`;
2. adds what must not be baked: the player's flashlight and the puzzle props, which move;
3. joins each ride to the rooms at its ends (`links::seam::join`), which adds only things that
   light themselves;
4. packs its meshes (`world/meshes.rs`): no spare room, no vertices without a triangle, and equal
   meshes once for all scenes, because neighbouring rides are built over the same hillside and one
   room has the same thing many times. This is after the bake, so it does not make a bake stale.
   Equal vertices are not joined: it would save 12 MiB more, but changes pixels along the edges.

So whatever stands in many places is built round its own origin and placed by its node, or added as
one `InstancedMesh` (`links::meshkit::add_copies`) where there are hundreds of it: copies written
into one large mesh are each held in memory.

The bake (`bake.rs`) uses Relic's CPU path tracer. It writes a lightmap atlas for static meshes
and an irradiance volume of probes for everything else. Lights listed in `Zone::baked` are baked
completely and then removed. Lights in the scene keep their direct light at runtime (specular,
shadow maps, light shafts) and only their bounce is baked. Ambient and hemisphere light is baked
as occluded sky light and then switched off. Emissive surfaces light their surroundings in the
bake. The environment map is never baked.

A bake is cached under `cache/` as `<name>-<quality>-<key>.png` (the atlas) and `.bin`, keyed by a
hash of everything it depends on, so only a changed scene bakes again. Material fields the baker
does not read (normal, roughness and occlusion maps, detail maps, parallax) and the order
textures were registered in are left out of the key. `--bake draft` (the
default) is fast and blotchy, `--bake final` is the quality for screenshots, and `--bake off`
(`--no-bake`) turns the baked-only lights into runtime lights so the scene is still lit.

## Render quality

`quality.rs` holds three presets. High is every effect each scene asks for at full resolution;
Balanced drops screen-space reflections, contact shadows and depth of field; Low keeps only the
look itself (tone mapping, grain, vignette). A preset masks a scene's post-processing; it never
adds to it.

Edges are the player's choice (`TemporalAa`), which presets and the governor leave alone. With
TAA upscaling (the default), Balanced renders at 67 % on each axis and Low at 50 %, and TAA
rebuilds the full resolution from the jittered frames. TAA alone renders at 80 % and 60 % and
stretches; with TAA off, SMAA smooths each frame and High adds 4x MSAA. TAA replaces SMAA and
MSAA where it is on, and keeps less of its history while the view moves (`MOTION_FEEDBACK`), so
a slide's walls do not smear. Upscaling rebuilds the display's full resolution, and the passes
after it run there, so on a display over 1.5 times the pixel budget (a phone, a Retina laptop)
the default gives way to TAA at the stretched scale, unless the player picked upscaling
(`TemporalChoice`). Every scene shares the window's one viewport, so the window drops TAA's
history when the scene on screen changes or the game's cut count moves on (a respawn, a
restart): nothing of the old view blends into the new. Captures start TAA over and let it
converge before each saved frame; `--seams` draws its frames in sequence, as the window does.

In Auto, the first frame classifies the device from the GPU adapter and what the host says (the
browser page fills in `SLIDEPARK_DEVICE`): a discrete or Apple GPU starts on High, an integrated
or unknown one on Balanced, a software renderer or a small phone on Low. A governor then counts
frames of play in windows of 180: when 135 of them take longer than 1/36 s it steps down one
preset, then waits 120 frames before judging again. Gaps over a quarter second (a hidden tab, a
change of scene) are not counted, and it never steps up, so it cannot swing back and forth.
Headless captures and tests use High, fixed, unless `--quality` asks for another preset. A
phone or tablet in the browser never starts above Balanced (Low with four cores or fewer, or
four gigabytes or less), whatever its GPU.

### What Terminus costs

The fullest room is Terminus on the last visit: a hall of glass, thirteen guests, and all of it once more
overhead. What each part of the picture costs there was measured in pairs, the same picture with it and
without it in turn, 60 of each (Apple M-series, 1600x900, High, on a machine busy with other work, so that
only the differences count; twice the same picture came out within 0.3 ms):

| Without | Saves |
| --- | --- |
| light shafts | 3.1 ms: off here since, there is nothing thick enough for a beam |
| screen-space reflections | 2.2 ms: kept, the wet setts are made of them; fewer steps save nothing |
| all ambient occlusion | 1.0 to 1.5 ms: kept; its bounce alone is 0.4 ms |
| the twelve lights that stand for the panes | 0.7 to 0.9 ms: eight of them now, by colour and side |
| the whole copy overhead | 0.4 to 0.9 ms: kept as it is, since a stand-in could save no more than that |
| contact shadows | 0.5 ms |
| shadows received by glass, lead and small iron; opaque panes | under 0.3 ms: left alone |
| shadows thrown by small iron; one cascade for two | under 0.3 ms, but the fullest picture had 1.41 million triangles instead of 1.77: done |
| end caps inside bent bars, which are one piece each now | 5 of 30 MiB of meshes, and 0.14 million triangles in the fullest picture: 1.27 |

On a calm machine, every visit measured in the same run (`--pace`, batches of four frames): the first
6.0 to 6.5 ms, the second 9.9, the third 9.1 and the last 10.9 to 11.5 ms, 1 batch in 20 of it over 13.9 ms
and none late; it was 16.2 ms before.

## Look

Every zone and link starts from `look::base()` and adjusts it, so the route reads as one film:
AgX tone mapping, restrained bloom, SSAO, SMAA (or TAA, see above), fine film grain and a soft
vignette. A zone sets its own exposure and may add light shafts, screen-space reflections,
contact shadows or depth of field. The whole route shares one golden-hour sun: the links' sky
is a painted cloud panorama on a dome, with matching sunlight, sky light, distance fog and
valley mist (`links/hill/sky.rs`).

## Gameplay and puzzles

A zone describes its interactive things as data (`interact::spec::Gameplay`): loose items,
sockets that take them, fixtures to operate, throw targets, dials and the combinations they make,
water that things float in, the effects all of these have on the scene, and the gate across the
exit. An effect runs once from a moment (a step done, a bell hit) or follows a state (the goggles on,
a dial at 3) forwards and back. `interact::Play` is the one piece of state the game owns for them: the session's
puzzles, each visited zone's runtime state, what the player is carrying and what the reticle is
on.

A carried item is not a rigid body: it rides a damped spring towards a point in front of the
player, and a swept sphere keeps it on the player's side of walls. Put down or thrown, it becomes
a loose rigid body, whose `Nature` says whether it falls, bounces, floats, hangs in the air or falls
upwards. Water lifts and slows it (`interact/float.rs`), and where that runs, as round the drain of
the Deep End, a function of place and water level says how fast, how steep and which way
(`interact/current.rs`).

A fixture or a dial may have a `Wheel` (`interact/wheel.rs`). The key then takes hold of its rim, and
while it is held the movement that would turn the head moves the hand instead (`Play::body` keeps
head and feet still): going round turns the wheel, through a `Rim` that gives it weight. How far a
fixture has been worked is state of its zone (`interact/runtime/work.rs`), forwards and back, and what
the wheel moves follows it through `Trigger::Holding`. Its pawl holds it when it is let go.

`Gameplay::passages` are openings that were walled up after 1988 (`interact/runtime/passage.rs`): each is
a solid box for the player and for loose things, except with the goggles on. Nothing is ever walled in:
the goggles do not go off while the player stands in one, and the wall waits for whatever lies in it.

Puzzle logic (`puzzle.rs`) is pure state: a puzzle is a short list of steps,
a step may need earlier steps first, and the exit asks whether the puzzle is solved. A step's objective
says what is the matter; its plainer words are for a player who has been stuck for a while. The exit
takes nobody until it is.

## HUD: Relic and Rune together

The window is a Rune app whose whole window is one Relic viewport (`app/window.rs`). The game
owns its scenes, camera and post-processing, so `relic-rune` is used in its host-owned form: the
view mounts an effect slot, and every frame the bridge's `on_frame` hook hands that slot the
game's current scene to render. Rune then composites the HUD over it in the same pass.

Each frame Rune calls the shell's `poll` (`app/shell.rs`), which steps the game in fixed ticks
and refreshes the HUD:

- `HudState` (`hud_state.rs`) is plain data the game fills once per tick.
- `HudModel` is the part of it that decides which elements exist and what they say. The view is
  a pure function of it, and Rune rebuilds the view only when it changes. Elements enter and
  leave on Rune transitions; nothing in the HUD keeps time.
- `HudLive` values are what moves every frame: the title fade, a held key's progress, labels
  pinned to points in the 3D scene, the statistics plate. Rune repaints them without rebuilding
  the view.

The HUD is laid out on a fixed-height canvas scaled to the window, and its look borrows from
1930s lido signage: cream lettering, teal enamel plates, thin brass rules. Its fonts are embedded
in the binary.

On small screens (`hud::Layout`) the canvas shrinks less than the window below 720 points tall,
so a phone's type stays readable, and the pause panel turns into two columns below 600. Every
edge element keeps clear of the safe area (`Cx::safe_area`: the notch, the rounded corners, the
home bar). `Overlays.device` names the input last used, keyboard, pad or touch, and every glyph
follows it: key caps, controller buttons, or enamel pills with the touch control's name. Held
upright on a touchscreen, a card asks for the phone to be turned and play pauses behind it.

### Touch input

Rune delivers raw multi-touch: each finger has its own id, and an element's `on_touch` claims a
finger for its whole life by returning `true` on its first event. Fingers on the scene go to
`app/touch.rs`, a pure state machine (`TouchPad`): the first finger on the left half is the
floating stick (its ring appears where the thumb lands and follows a thumb that drags far past
it), a finger elsewhere is the look drag. The stick goes through the controller's radial dead
zone and feeds `Controls::set_touch` beside the pad; a drag turns through the mouse's look path
at `TOUCH_SENSITIVITY`. Each on-screen button (`hud/touch.rs`) claims its own finger, so the stick,
a look drag and a held Use work at once. The title's tap stays on Rune's built-in press, which
runs inside the browser's gesture, so sound and the screen wake lock can start from it. Touch
never takes the pointer lock.

The touch layer appears only once a finger is used, or when the window says its main pointer is
a finger (`Cx::touch_controls`), so a desktop is unchanged.

## Audio

Sound watches the game rather than being driven by it. Once per drawn frame `audio::observe`
reads public game state into a plain snapshot, the `Director` turns successive snapshots into a
mix (one-shot cues plus the levels of the ambience beds and loops), and `audio::out` sends it to
the device through `kira`. What has a place in the room goes through `audio/space.rs` first: the
engine's mixer on the audio thread gives it a direction for both ears, the echo of the room (`audio/zones.rs`)
and the walls in between, which are the colliders the player bumps into. The director and the sound math (distance attenuation, panning, bed
crossfades, footstep cadence) are pure and tested without a device. What a room sounds like is in
plain tables: its beds, loops and solved puzzle in `audio/zones.rs`, and what answers a hit or a use,
step by step in time with the animation, in `audio/answers.rs`. What goes by on a slide under the hill
is in `audio/passing.rs`, by how far along the ride it is and not by the clock, so that it fits
however fast the rider is; in the same way `audio/winding.rs` has what a wheel does on its way round
under the hand. The film sets of 1936 call out what can be heard by a name (`Acts::cue`); what each
name sounds like is in `audio/voices.rs`, and a test there fails for a name without a sound. The film
over those rooms and the applause of opening night are in `audio/director/film.rs`, and
`audio/reels.rs` has the rides between them. A room says once that something is heard (`Acts::cue`,
or `Acts::note` for a sound that is played at an exact pitch), or in every tick that something goes on
(`Acts::keep`): that is over soon after it is not said any more. Every file is decoded at start-up. Only the windowed
game opens a device; headless runs and tests never do. Most of the sounds were generated with Stable
Audio 3 Small-SFX, and some computed by scripts ([sources](assets/audio/SOURCES.md)). For whoever cannot listen, a
test writes down what a run is heard to do (`audio/tape.rs`) and `assets/audio/tools/listen.py` mixes and measures it.

## The narrator

`narrator.rs` is pure state. Once per tick `game/narrate.rs` tells it a `Moment` (the place by its
name in the zone registry, the chapter and visit, the puzzle's steps, the goggles, what is carried), and it
says the first line of the lap's table that fits and has not been said, at least 20 seconds after the last. It
waits for toasts, and breaks off for the title, the last card and any picture that is to be looked at with
nothing over it. A line for a zone that is not in the registry is never reached and does no harm.

The line goes out as `HudState::subtitle`, whatever the player has chosen: the setting only decides whether
the HUD writes it and whether `Audio` plays it, so a run is the same with it on or off.

A recording is `assets/voice/<id>.ogg`, best mono at 24 kHz; a line without one is only written. The audio
library keeps what it decodes at eight bytes a sample, so `audio/speech.rs` decodes with it at start-up,
keeps 16-bit mono (2.9 MB a minute at 24 kHz), and is a sound of its own to the mixer: the recording in the
middle and a faint second copy 42 ms behind. Everything else is on a track that goes down 5 dB meanwhile.
`cargo test narrator::tests::the_lines_as_a_page -- --ignored` writes all lines into the file that
`LINES_PAGE` names, for whoever records them.

## One frame

In the window, each frame:

1. Rune's `poll` steps the game by the elapsed time in fixed ticks and refreshes the HUD model
   and live values.
2. The bridge's frame hook asks the shell for a `FrameView` (the current scene, camera and
   post-processing) and presents it in the viewport slot; then sound is brought up to date with
   the game.
3. Rune composites the HUD over the scene.

The headless captures render the same `FrameView` through `render.rs`: Relic's
`EmbeddedViewport`, a scene pass into HDR, then the post chain. With `--hud` they run the same
Rune app on Rune's headless stepper instead, so the screenshots show what the window composites.

## The web build

The same binary compiles for `wasm32-unknown-unknown`; `scripts/web-build.sh` runs Rune's wasm
build and adds the page and the assets. What differs in the browser:

- **No baking.** A final bake takes minutes per building, too long for CI, so the bakes are
  committed: `--export-web web` loads the whole park at final quality (from `cache/` where it
  can), writes the bake of each scene that has one to `web/bake/` and lists every file the load read, by the scene
  that first read it, in `web/files.txt`. In the browser `BakeQuality::Shipped` loads those bakes
  by name. Run it again after changing a scene, its textures or its lights.
- **Files arrive over the network.** `Files` is the one loader: in the window it reads
  `assets/`, in the browser it answers from memory. `scripts/web-assets.py` copies the listed
  files into the site, re-encodes PNGs as lossless WebP where that is smaller, and writes
  `assets/manifest.txt` with every file's size, so the total is known up front. The page
  (`web/index.html`) shows the loading screen while the wasm downloads, then fetches the files
  in manifest order on six connections; the game builds each scene as soon as its files are
  in, so downloading and building overlap.
- **One scene's pixels at a time.** A page has 4 GiB for everything, and the park's textures
  decode to 3 GB. Each scene's textures go to the GPU as soon as the scene is built
  (`app/boot/upload.rs`), the renderer keeps its copies for good (`Renderer::keep_textures`), and
  the scene and the asset cache let go of the pixels before the next scene is built. Until the
  browser has handed out a GPU it builds no more than three scenes. So code that
  *reads* a texture's pixels asks for `Assets::pixels`, which decodes the file again if need be,
  and a file read again after its scene is built stands in `KEPT` (`app/boot.rs`). Nothing can
  upload a kept texture again: if the browser takes the GPU device away, a screen says so and asks
  to reload the page. Nor can it be made smaller, so the size is settled when the page starts
  (`assets/shrink.rs`): a page that starts on Low, by `?quality=low` or because the device calls
  for it, decodes every texture halved until it has no more than 1024 x 1024 texels. A change to
  or from Low later, by the player or the governor, leaves the textures as they are; the page has
  to be loaded again for that. The test `the_site_loads_scene_by_scene_within_its_memory` holds every
  scene and the park to a budget: the meshes, instances and probes of all four laps take 629 of
  640 MiB.
- **The loading screen** (`app/boot`) is Rune, in the HUD's style: bytes loaded of the total,
  one pip per scene, and what it is fetching or building. It lifts into the title.
- **Sound** decodes from memory and opens on the first click or key, as browsers require.
  The controller is read through the browser's Gamepad API.
- **Phones and tablets** (the page says `mobile`) render at most 1280 x 720 pixels before the
  preset's scale (a computer: 1600 x 900), however dense the screen, and load every texture
  halved by 2x2 averaging until it has no more than 512 x 512 texels, or a quarter of that for
  relief and roughness maps (`assets/shrink.rs`). At full size the park's textures decode to
  about 3 GB of pixels, which a mobile browser tab cannot hold; halved they come to about
  600 MB. Pictures the game draws itself keep to the same size, and colour that looks the same at
  half of it is halved once more. On every device a picture that several scenes have is held once
  (`world/textures.rs`). The site ships one set of files, so nothing is
  downloaded twice, and the shipped bakes still apply. `--mobile` loads textures the same way in
  the window, to see what a phone sees.
- **The mouse** is captured with Rune's declarative pointer lock (`Capture::Element`): a click
  on the scene, or on Resume, captures it, and the HUD asks for that click while play has no
  lock. The browser ends the lock on Esc, and the game pauses when it does.
- **One thread.** Everything that is spread over threads in the window runs on one.
- **Installable.** `web/manifest.webmanifest` (fullscreen, landscape, relative to the site so it
  works under any path) and the icons in `web/icons/`, rendered with Rune by `--icons web/icons`
  (`hud/icon.rs`), make the site an app that opens from the Home Screen without the browser's
  bars. The page asks for fullscreen on the first tap, which Android and iPad grant; an iPhone
  grants it to no page, so there the page sets `homeScreenHint` in `SLIDEPARK_DEVICE` (an iPhone
  browser, not the installed app, not closed before) and the title shows a small card
  (`hud/install.rs`) explaining Add to Home Screen. It leaves when play starts and does not
  return that visit; its close button calls the page's `dismissHomeScreenHint`, which
  remembers in `localStorage`.

`--site DIR` plays a built site natively through the same loader, and `--loading-shots OUT`
captures its loading screen frame by frame.

## Testing and headless capture

- **Logic** is unit tested where it lives: the player, puzzles, scripts, carrying, the title,
  rails and joins, controls, the HUD model and the audio director.
- **The full route** is a test: `cargo test` plays the scripted route of both laps, every room and
  every ride, with baking off and no GPU, checks that no exit opens before its puzzle is
  solved, and that the route replays exactly. A script that gets stuck fails it.
- **The shell** is driven through Rune's headless runtime with real key events and the real
  view, without a GPU. The audio director is run against the full route with no device.
- **Visual checks** are headless captures: `--playthrough` writes numbered frames and prints
  draw calls and triangles for each, `--shots` writes every scene's named shots, `--hud-tour`
  writes every HUD element, and `--seams` measures every change of scene. Judge light on
  `--bake final`.

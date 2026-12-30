# Links

The rides between the buildings: three waterslides down the hillside, the tram back up, and the
slides under the hill that the second lap leads to.
Commands run from the repository root. How a ride hands the player from one scene to the next is
in [ARCHITECTURE.md](../../ARCHITECTURE.md#links-and-seamless-scene-changes).

```bash
cargo run --release -- --link slide-cinema-depot                       # ride one link in the window
cargo run --release -- --shots out/shots --link slide-cinema-depot     # its named shots
cargo run --release -- --playthrough out/play --link slide-cinema-depot   # ride it, numbered PNGs
cargo run --release -- --seams out/seams                               # every change of scene, measured
cargo run --release -- --seams out/seams --link slide-cinema-depot     # one ride's seams
```

## The rides

Each entry of `LINKS` names the zones it joins. The first one to leave a zone is the one the park's
map shows, and those four make a loop. [`src/route.rs`](../route.rs) decides which ride a way out
leads to: the map's on the first lap, the rides under the hill on the second.

| `--link` | The ride |
| --- | --- |
| `slide-observatory-greenhouse` | Over the edge of the summit with the whole park below, a helix hung from a mast high over the slope, and a plunge through the glasshouse roof. Teal, turning coral where the tube closes for the roof. |
| `slide-greenhouse-cinema` | Out of the greenhouse's west gable, back along the glass roof, long banked bends across the hill and a hook round the back of the cinema. Teal. |
| `slide-cinema-depot` | A wide sweep over the meadow looking back at the cinema, then the fast run down the valley into the depot's roof. Coral. |
| `tram-depot-observatory` | Out of the dark shed, along the valley floor, up the long curve past the greenhouse and the slides, and round the summit to the observatory's dome against the sunset. The passenger sits on the right-hand bench, looking across the car. |
| `slide-observatory-hall` | The second lap's first slide: the wrong colour, and longer than there is hill. Rings of every colour, long windows with the sea outside, and the hall's nine numbers along the last bend, two of them the wrong way round. |
| `slide-hall-hall` | A wrong mouth: past the same waiting room three times, behind a long pane, with its chair nearer each time, and back to the Landing Hall behind somebody's wet feet on the ceiling. |
| `slide-hall-whale` | Into Phase Two. Half way the tube has no roof, and it crosses a beach at the bottom of the sea, along a lamplit pier. |
| `slide-hall-cistern` | Into the Cistern: dark iron after a lamp that runs ahead on a rail, a brick culvert with its river on the ceiling, and iron with windows on black water. |
| `slide-hall-deep-end` | Into the Deep End, down the middle of a swimming bath that turns over round the rider. |
| `slide-whale-hall` | Back to the hall through a length of tube that nobody finished, and one where their lamp still swings. |
| `slide-cistern-hall` | Back through iron whose drops fall up, a brick bore where a stream leaves the floor and takes the crown, and under an open hatch. |
| `slide-deep-end-hall` | Back through a tiled length, with a duck, a ball and a ring that are going down too, and ducklings that come up to meet her. |
| `slide-hall-greenhouse` | The way out: sickly yellow turning to the park's own coral. |
| `slide-greenhouse-house` | The third lap's first slide: the park's own way to the cinema, ninety years early. |
| `film-house-pier` | To the Pier: the slide flakes away into a strip of film, which opens between painted houses, rears up and becomes a wave. From here on the player sits on a trolley, which stays level whatever the walls do. |
| `corridor-house-hotel` | To the Hotel: the tube squares off into a hotel corridor that turns over round the rider, waiter and all. |
| `model-house-miniature` | To the Miniature: the hillside of the first lap again, whose trees turn to sponge and whose bolts grow. |
| `beam-pier-house`, `beam-hotel-house`, `beam-miniature-house` | Back: up the beam of the projector and out through its lens, with the reel just found playing in it. The third time the film jams, and burns. |
| `slide-house-depot` | The last lap: the first lap's own slide from the cinema to the depot, from the house it was. |
| `tram-depot-terminus` | The late tram, which does not stop: `late.rs`, with a table of what happens when, and `late/`. The car stays level while the rails climb (`Rail::upright`). `passage.rs` is the tunnel out of the depot's night, which hides the hill until its mouth has passed the car, `sign.rs` the lit box with the destination, `evening.rs` takes the valley from the last sun into the blue hour, `stop.rs` is the halt by the observatory, `mist.rs` what is within the cloud, `whale.rs` with `whale/` the old whale at the window, `water.rs` water and kelp, `lights.rs` the neon and the lamps that go round with it, `train.rs` the front that opens onto the same car, and `landing.rs` the lantern at the end, with Terminus behind it (`zones/terminus/distant.rs`). The bell cord sends a hoop of light down the train (`rings.rs`). |
| `slide-terminus-*`, `slide-*-terminus` | From Terminus to the Deep Sky, the Cutting Room, the Other Yous and the last door, and back. One tube at both ends (`lucid.rs`). To the Deep Sky it is the star tube, a lattice of iron and lit glass through the night, twice under the cloud into the sea (`lucid/down.rs`), with a shoal that is fish below and shooting stars above (`lucid/down/escort.rs`); back it goes through the whale and out by her blowhole (`lucid/through.rs`), on nothing but water (`through/flow.rs`): from her tongue to a bank of cloud there is no tube and no trough, and the tube begins in that cloud, where nobody sees it. Her throat and the water in it have one shape and one look in the room and in the ride (`zones/deep_sky/looks/whale/gullet.rs` and `stream.rs`), so that they meet in the plane of the opening. To the Cutting Room it is a vortex of slides on a light table (`lucid/vortex.rs`), back a ribbon of film, a projector and its beam (`lucid/projector.rs`); both show the sheet `assets/links/late/vortex.jpg` (`lucid/film.rs`). To the last door it is a river down a valley of mushrooms to that room's sea (`lucid/again.rs`), full at first and then quieter and quieter; `lucid/again/course.rs` has the way and is where everything else gets its places from, by metres along it. To the Other Yous it is a tube of glass in mist, among sixteen others that wind round it like a rope (`lucid/rope.rs`; `strands.rs` has where they are, `waves.rs` who waves when), back a bore of tiles that three streams wind round (`lucid/spiral.rs`); the robes in both are `lucid/crowd.rs`. |

## Something to use on the way

A ride can have one thing to use, by the key that uses things in a room (`cord.rs`): put a `Cord` into
`Link::cord` and keep a clone of its `aboard`, which says how far the ride is, how often it was pulled and
where. `animate` reads that. `scripted` is where the scripted player pulls it.

## How a link is built

A link is its own `Scene` in hill space (`hill.rs`: metres, `+Y` up, the slope falling towards
`+Z`, the sun low down the valley), a `Rail` sampled from a curve, and a `RideSpec` (`slide` or
`tram`). `Link::marks` name the ride progress values at which the playthrough takes a screenshot.

- `rail.rs`: the rail, the ride's motion and its camera.
- `tube.rs`: the waterslide tube builder, `add_tube(&mut scene, &rail, &TubeStyle)`: translucent
  sections, steel hoops, the water film and the sleeves at both ends. A section is closed, open at
  the top or, under the hill, `Glazed`: a window in each side, with the sea drawn on the glass by
  the wall's own shader (`tube/wall.rs`). `tube/far.rs` builds the cheaper version seen from the
  hillside.
- `hill.rs` and `hill/`: the shared exterior set: terrain, sky, trees and meadow, paths and
  props, the four buildings seen from outside, the towers that carry the slides.
- `slides.rs` and `slides/`: the three slide courses, laid out as straights and arcs, and their
  steelwork.
- `under.rs` and `under/`: the rides under the hill, all one tube with no hillside round it, and
  what each has half way: `first.rs` the colours and the sea behind the windows, `to_whale.rs`,
  `to_cistern.rs` and `to_deep_end.rs` the ways in, `returns.rs` the ways back (`returns/office.rs`
  is the waiting room, a real room with traced light of its own), and `home.rs` the street under the
  sea on the way out. `make.rs` is what the tubes are built of on the way
  (drowned gelcoat, riveted iron, tiles with panes, boards), `make/iron.rs` the dark iron lengths
  with their own lamps, `returns/arrivals.rs` the one thing each ride to the hall ends with, and
  `heard.rs` what each sounds like.
- `whale.rs` and `whale/`: the whale, one body and one painted skin for every place that shows it:
  outside the windows of the second lap's first slide, over the beach on the way to Phase Two
  (there with the roof's straps still on) and over the greenhouse at the very end. Its swimming is in
  its shader; `skin.rs` repeats the sum for the tests, so change both together.
- `tram.rs` and `tram/`: the tram ride and the car built around the passenger.
- `join.rs`, `door.rs`, `seam.rs`: how a ride meets the buildings at its ends. A zone describes
  the tube or door its rides use with `Zone::ways_out` and `Zone::way_in`. Rides that share a mouth
  and look alike there share one lining of it. The ride's own copy of that lining has no outside, so
  under the hill it is shown only while it can be seen down the tube, never from a window.
  A way in with no window or gap may say so (`Chute::without_windows`): what does not show through
  its lip, or in the water that does, is then not drawn until the rider is out (`src/game/peek.rs`).

Keep the first and last 6 m of every rail enclosed, so the change of scene happens out of sight. Or let the
ride begin or end in the open.

### In the open

A ride can go through an opening of a room instead of a tube. One sees the ride in it from afar, its own scene
and no picture of it, and the scenes are exchanged a hand's breadth before its plane. Nothing is built at that end.

- The ride: `Bore::open` says at which of its ends (`(begins, ends)`), and it lays no tube there. Its first metres
  are seen from the room, so there has to be something round them, and nothing may stand in the plane.
- The way out of the room: `Gate::Open(Gap)` in `Zone::ways_out`, with the middle of the opening, the way through,
  its `radius` and how deep `within` the room it lies from where the ride is taken. Hang a
  `portal::hole::Hole` in the same `Gap`, put a clone of it into `Zone::holes`, and tell it in `animate` what is to be
  seen: `Shows::Nothing` (free), `Shows::Soon` a few seconds before it opens, `Shows::Ride(light)`. While the player
  is on their way through it is open whatever the room says.
- The way into a room: `Zone::way_in = Some(Gate::Open(gap))`, `within` metres before where the rider gets off. There
  is no picture here: what the ride's last metres show has to stand in the room in the same place (`Placement::align`
  puts the end of the rail in the middle of the gap), and `--seams` says how well it does.
- With `--zone` the ride is not loaded, and the opening is a soft dark. One ride at a time is filmed, and only
  while its opening is in the picture: it is drawn once more then, so look at the frame time.
  The first filming is one long frame (some 0.12 s), and so is the first after the goggles changed: let `Shows::Soon`
  begin where that does not hurt.
Record where every file in `assets/links/` came from in
[`assets/links/SOURCES.md`](../../assets/links/SOURCES.md); the scripts that draw them are in
`assets/links/tools/`.

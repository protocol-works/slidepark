# Links

The rides between the buildings: three waterslides down the hillside and the tram back up.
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

`LINKS[i]` leaves `ZONES[i]` and arrives at `ZONES[(i + 1) % 4]`, so the route is a loop.

| `--link` | The ride |
| --- | --- |
| `slide-observatory-greenhouse` | Over the edge of the summit with the whole park below, a helix hung from a mast high over the slope, and a plunge through the glasshouse roof. Teal, turning coral where the tube closes for the roof. |
| `slide-greenhouse-cinema` | Out of the greenhouse's west gable, back along the glass roof, long banked bends across the hill and a hook round the back of the cinema. Teal. |
| `slide-cinema-depot` | A wide sweep over the meadow looking back at the cinema, then the fast run down the valley into the depot's roof. Coral. |
| `tram-depot-observatory` | Out of the dark shed, along the valley floor, up the long curve past the greenhouse and the slides, and round the summit to the observatory's dome against the sunset. The passenger sits on the right-hand bench, looking across the car. |

## How a link is built

A link is its own `Scene` in hill space (`hill.rs`: metres, `+Y` up, the slope falling towards
`+Z`, the sun low down the valley), a `Rail` sampled from a curve, and a `RideSpec` (`slide` or
`tram`). `Link::marks` name the ride progress values at which the playthrough takes a screenshot.

- `rail.rs`: the rail, the ride's motion and its camera.
- `tube.rs`: the waterslide tube builder, `add_tube(&mut scene, &rail, &TubeStyle)`: translucent
  sections, steel hoops, the water film and the sleeves at both ends. `tube/far.rs` builds the
  cheaper version seen from the hillside.
- `hill.rs` and `hill/`: the shared exterior set: terrain, sky, trees and meadow, paths and
  props, the four buildings seen from outside, the towers that carry the slides.
- `slides.rs` and `slides/`: the three slide courses, laid out as straights and arcs, and their
  steelwork.
- `tram.rs` and `tram/`: the tram ride and the car built around the passenger.
- `join.rs`, `door.rs`, `seam.rs`: how a ride meets the buildings at its ends. A zone describes
  the tube or door its ride uses with `Zone::way_out` and `Zone::way_in`.

Keep the first and last 6 m of every rail enclosed, so the change of scene happens out of sight.
Record where every file in `assets/links/` came from in
[`assets/links/SOURCES.md`](../../assets/links/SOURCES.md); the scripts that draw them are in
`assets/links/tools/`.

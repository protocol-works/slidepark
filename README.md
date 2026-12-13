# slidepark

A walkthrough demo for the [Relic](https://github.com/protocol-works/relic) 3D engine: four
abandoned hillside buildings joined by waterslides.

It lives outside the engine repository so its scenes and assets do not add to the engine's size.
The engine is a git dependency pinned to one commit in `Cargo.toml`.

## Status

The shared foundation: first-person play, the zone and link interfaces, the light bake, and a
scripted playthrough. The observatory is a blockout, the greenhouse, cinema and depot are
placeholder rooms, and the slides and tram run over a blockout hillside. `AGENTS.md` describes
how the zones are built.

## Run

```bash
cargo run --release                             # play in a window
cargo run --release -- --playthrough out/play   # scripted playthrough, numbered PNGs, no window
cargo run --release -- --shots out/shots        # every scene's named shots, no window
cargo run --release -- --help                   # all flags
```

Click the window to capture the mouse. Every building's way out is shut until its small puzzle
is solved: something to find, carry and fit, then a wheel, lever or switch to work.

| Key | Action |
| --- | --- |
| W A S D | move |
| Shift | sprint |
| Space | jump |
| Enter | start, from the title |
| E / left mouse | pick up, place, use (hold to turn a valve), ride once the exit is open |
| Q | put down what you carry |
| Right mouse | throw it |
| F | flashlight |
| F5 | new game |
| Esc | release the mouse |

A game controller (Xbox layout) works too: left stick walks (click it or hold LT to run), right
stick looks, A uses (hold to turn a valve), B puts down, RT throws, X is the flashlight, Y jumps,
Start pauses, View shows render statistics, D-pad up and down toggle puzzle hints and sound.

`--zone NAME` or `--link NAME` loads one scene only. Lighting is baked on first run and cached
in `cache/`; `--bake final` gives the quality meant for screenshots and `--no-bake` skips it.

## Reference images

`refs/` holds AI-generated concept images used as visual targets. They are not shipped assets.

# slidepark

A walkthrough demo for the [Relic](https://github.com/protocol-works/relic) 3D engine: four
abandoned hillside buildings joined by waterslides.

It lives outside the engine repository so its scenes and assets do not add to the engine's size.
The engine is a git dependency pinned to one commit in `Cargo.toml`.

## Status

A blockout of the first scene, the observatory. Planned route: observatory, greenhouse, cinema,
tram depot, then a tram back up the hill.

## Run

```bash
cargo run --release -- --out out/observatory.png
```

Renders one frame without opening a window. `--size WxH` sets the image size.

## Reference images

`refs/` holds AI-generated concept images used as visual targets. They are not shipped assets.

# Third-Party Notices

slidepark is licensed under `MIT OR Apache-2.0`. It depends on the following third-party code and
ships the following assets, each under its own license. Where an asset folder has a `SOURCES.md`,
that file is the record for every file in it.

## Direct dependencies

| Crate | Purpose | License |
| --- | --- | --- |
| [`relic`](https://github.com/protocol-works/relic) | The 3D engine (git dependency, `image` and `webp` features) | MIT OR Apache-2.0 |
| [`relic-rune`](https://github.com/protocol-works/relic) | Hosts the Relic viewport inside the Rune app | MIT OR Apache-2.0 |
| [`rune`](https://github.com/anomalyco/rune) | The UI framework the HUD and window are written in (git dependency) | MIT |
| [`kira`](https://github.com/tesselode/kira) | Audio playback and mixing (`cpal` backend, FLAC) | MIT OR Apache-2.0 |
| [`png`](https://github.com/image-rs/image-png) | PNG output for headless captures and the bake cache | MIT OR Apache-2.0 |

`Cargo.toml` patches five crates with the copies Rune carries at its pinned revision, as Rune
requires:

| Crate | License |
| --- | --- |
| `wgpu-hal` | MIT OR Apache-2.0 |
| `naga` | MIT OR Apache-2.0 |
| `winit` | Apache-2.0 |
| `sctk-adwaita` | MIT |
| `parley_engine` | Apache-2.0 OR MIT |

Transitive dependencies are covered by their own licenses; run `cargo tree` to list them.

## Fonts

| Font | Used for | License | Record |
| --- | --- | --- | --- |
| Inter (variable) | HUD lettering | SIL Open Font License 1.1 | [`assets/hud/SOURCES.md`](assets/hud/SOURCES.md) |
| IBM Plex Mono Medium | HUD figures | SIL Open Font License 1.1 | [`assets/hud/SOURCES.md`](assets/hud/SOURCES.md) |
| Inter SemiBold | The 3D title logo | SIL Open Font License 1.1 | [`assets/shared/fonts/SOURCES.md`](assets/shared/fonts/SOURCES.md) |

The HUD fonts' license texts are kept beside them in `assets/hud/`.

## Sounds

The sounds in `assets/audio/` were generated with Stable Audio 3 Small-SFX, except for the waltz and
the piano's notes, which a script of this repository computes. The model weights and
their outputs are covered by the Stability AI Community License (see the model card); the
inference code is MIT-licensed. What that license allows for the generated sounds needs
confirming before they are redistributed. Prompts, seeds and processing are recorded
in [`assets/audio/SOURCES.md`](assets/audio/SOURCES.md).

## Textures

In the folders that record their sources, every texture was made for this project: drawn
procedurally (many by the scripts in `assets/links/tools/`) or generated with an image model and
then processed. Nothing in them was downloaded. See [`assets/links/SOURCES.md`](assets/links/SOURCES.md) and
[`assets/greenhouse/SOURCES.md`](assets/greenhouse/SOURCES.md). `assets/observatory/`,
`assets/cinema/` and `assets/depot/` (including the concept images in their `concept/` folders)
have no `SOURCES.md` yet, so their sources are not recorded here.

## Reference images

`refs/` holds AI-generated concept images used as visual targets during development. They are not
used by the game.

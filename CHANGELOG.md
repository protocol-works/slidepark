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

[Unreleased]: https://github.com/protocol-works/slidepark/commits/main

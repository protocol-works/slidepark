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
- Play in the browser: `scripts/web-build.sh` builds a static WebGPU site with the light
  prebaked (`--export-web`), a Rune loading screen that counts the real bytes of a download of
  about 215 MB, sound after the first click, and pointer lock. `.github/workflows/pages.yml`
  publishes it to GitHub Pages.
- Phones and tablets in the browser: a floating stick under the left thumb, drag to look on the
  right, thumb-sized Use, Drop, Throw, Jump, Torch and Pause buttons that show only when they do
  something, tap to start, a pause panel that works by tap, touch names on every hint, a HUD
  scaled for small screens that keeps clear of the notch, a card asking to turn the phone
  sideways, full screen and a wake lock on the first tap, and smaller textures and fewer pixels
  so the park fits a phone's memory and GPU. `--mobile` previews the texture path natively.
- An installable browser build: a web app manifest and Home Screen icons (rendered by
  `--icons`), so the park opens fullscreen from the Home Screen. On an iPhone, where Safari
  allows no page fullscreen, the title shows a one-time card explaining Add to Home Screen.
- Render quality: Low, Balanced, High or Auto on the pause panel and `--quality` (`?quality=` in
  the browser). Auto picks a preset from the GPU and steps down while frames stay slow.
- Temporal anti-aliasing: TAA and Upscaling switches on the pause panel, `--taa
  off|native|upscaled` (`?taa=` in the browser), on and upscaling by default. TAA replaces SMAA
  and settles thin wires, fences and foliage that crawled; with upscaling, Balanced and Low
  render at 67 % and 50 % and TAA rebuilds the full resolution, so they look sharper than the
  stretched 80 % and 60 % did, for less. A change of scene, a respawn or a restart starts TAA
  over, so nothing of the old view lingers, and captures let it settle before they are saved.
  `--quality` now applies to captures too. On a display over 1.5 times the pixel budget, TAA
  runs at the stretched scale instead of upscaling, unless upscaling was picked.

### Changed

- The greenhouse flood is real water instead of a mirror: faint ripples waver the reflection
  of the ironwork, and the floor tiles and the pool's mosaic show through a green, silty body
  that darkens with depth.
- Leaves, grass, reeds, ivy and the cinema's torn screen let light through: backlit by the low
  sun or the projector they glow yellow-green or warm white instead of going flat and dark.
- Cut-out foliage, ivy, torn plaster, decals and the slides' broken panels have smooth edges at
  High quality (alpha-to-coverage on the 4x MSAA target) instead of jagged ones.
- Walls and floors hold up close: a fine stone or wood grain tiled over the plaster, concrete,
  brick, stone and boards hides where their textures repeat, and the joints of the
  observatory's ashlar and flagstones, the depot's brickwork and setts and the cinema's tiles
  sink in by parallax occlusion when seen at an angle. The grain is drawn at load, so the
  download grows only by the observatory's four small height maps.

[Unreleased]: https://github.com/protocol-works/slidepark/commits/main

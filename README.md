# slidepark

A defunct 1930s water park, built through four abandoned buildings on a hillside at golden hour,
played in first person. An observatory, a flooded greenhouse, an Art Deco cinema and a tram depot
are joined by three waterslides and a tram back up the hill. Each building has a small puzzle that
unlocks the next ride, and the scene changes as you ride from one building to the next with no
cut and no fade.

Go round once and the tram brings you back to where you began. The first slide is the wrong colour
now, and somebody has left a pair of goggles on the desk. Go round again, look up when the sea has
gone, and there is a third way through: a summer that was only ever filmed, in black and white.

It is a demo for the [Relic](https://github.com/protocol-works/relic) 3D engine: a Relic scene
with a HUD written in [Rune](https://github.com/anomalyco/rune) over it, baked light, generated
textures and generated sound.

<p align="center">
  <img src="demo/slidepark-poster.jpg" alt="The title screen: a brass SLIDEPARK logo floating over the observatory telescope, with the sunset through the dome slit" width="100%">
</p>

<p align="center">
  <img src="https://img.shields.io/badge/rust-1.99.1-orange" alt="Rust 1.99.1">
  <img src="https://img.shields.io/badge/unsafe-forbidden-success" alt="unsafe forbidden">
  <img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue" alt="License">
</p>

<table>
  <tr>
    <td><img src="demo/gallery/slide-helix.jpg" alt="The first slide, spiralling down an iron mast over the valley" width="100%"></td>
    <td><img src="demo/gallery/greenhouse-nave.jpg" alt="The flooded greenhouse, with the slide coiling through the palm house" width="100%"></td>
  </tr>
  <tr>
    <td><img src="demo/gallery/slide-glasshouse.jpg" alt="The second slide running past the glasshouse at sunset" width="100%"></td>
    <td><img src="demo/gallery/cinema-screen.jpg" alt="The cinema stage: the film still playing on the torn screen, the slide bursting through the wall" width="100%"></td>
  </tr>
  <tr>
    <td><img src="demo/gallery/slide-cinema-front.jpg" alt="The third slide passing the Art Deco cinema" width="100%"></td>
    <td><img src="demo/gallery/depot-hall.jpg" alt="Sun shafts through the tram depot's broken skylights" width="100%"></td>
  </tr>
  <tr>
    <td><img src="demo/gallery/depot-tram.jpg" alt="The working tram, ready to go back up the hill" width="100%"></td>
    <td><img src="demo/gallery/tram-window.jpg" alt="The park from the tram on its way back up" width="100%"></td>
  </tr>
</table>

## Play

```bash
cargo run --release                     # the whole park, from the title
cargo run --release -- --zone cinema    # one building only (faster to start)
cargo run --release -- --help           # every flag
```

The first run bakes each building's light and caches it in `cache/`, so later starts are quick.
Press Enter or click to start, and click the window to capture the mouse.

| Key | Action |
| --- | --- |
| W A S D or arrows | walk |
| Shift | run |
| Space | jump |
| E or left mouse | pick up, fit, operate, ride once the way out is open (hold, and go round with the mouse, to turn a valve) |
| Q | put down what you carry |
| Right mouse | throw it |
| F | flashlight |
| V | the goggles, on and off, once you have found them |
| H | puzzle hints: labels on the things the puzzle still needs |
| M | sound on or off |
| N | narrator: voice and subtitles, subtitles only, off |
| F1 | render statistics |
| F5 | start again, from the title |
| Esc | pause and release the mouse |

A game controller (Xbox layout) works too: left stick walks (click it or hold LT to run), right
stick looks, A uses (hold and circle the right stick to turn a valve), B puts down, RT throws, X is
the flashlight, Y jumps, RB switches the goggles, Start pauses, View shows render statistics, D-pad
up and down toggle puzzle hints and sound.

On a phone or tablet, held sideways, the controls are on the screen:

| Touch | Action |
| --- | --- |
| Left thumb, anywhere on the left half | a stick appears under it: walk, push past the ring to run |
| Right thumb, on the right half | drag to look |
| Use (bottom right, named for what it does) | pick up, fit, operate, ride (hold, and circle with another finger, to turn a valve) |
| Drop, Throw | put down or throw what you carry (shown only while carrying) |
| Jump, Torch | jump; the flashlight |
| Then, Now | the goggles, on and off, once you have found them |
| Pause (top right) | the pause panel, with the quality buttons |

Buttons that would do nothing are hidden. A key, a mouse click or the controller switches the HUD
back to its keyboard or controller names.

The pause panel sets the render quality: Low, Balanced, High, or Auto, which picks a preset from
the GPU and lowers it while frames stay slow. `--quality low|balanced|high|auto` sets it from the
start. Its TAA and Upscaling switches (`--taa off|native|upscaled`) set how edges are smoothed:
with upscaling, the default, the lower presets render fewer pixels and TAA rebuilds the full
resolution (on a display much denser than the pixel budget, the default is TAA without
upscaling).

## Play in the browser

**[Play it at protocol-works.github.io/slidepark](https://protocol-works.github.io/slidepark/)**

The park also runs in a browser with WebGPU (a current Chrome, Edge or Safari; on a phone, Chrome
on Android or Safari on iOS 26 or later). The page downloads about 270 MB the first time, with a
loading bar, then plays as the window does. Click to start and capture the mouse; Esc releases it
and pauses. On a touchscreen, tap to start (the page also asks for the whole screen, where the
browser allows it). `?quality=low` in the address sets the quality, `?taa=off` the anti-aliasing,
and `?zone=hall` (any room's name, as `--zone` takes it) starts on foot in that room.

An iPhone gives a web page no fullscreen, so on an iPhone add the park to the Home Screen (Share,
then Add to Home Screen) and open it from there: it then plays fullscreen, without Safari's bars.
The title offers this once. On Android, "Install app" or "Add to Home screen" does the same.

```bash
./scripts/web-build.sh out/web                    # the static site: page, wasm and assets
python3 -m http.server 8000 -d out/web            # then open http://localhost:8000
```

The build needs the `wasm32-unknown-unknown` target, the `wasm-bindgen` CLI at the version in
`Cargo.lock`, Python 3.11 or later and `cwebp`. Any static HTTPS host serves the folder;
`.github/workflows/pages.yml` publishes it to GitHub Pages from `main`.

## Headless

Every mode below renders without a window and writes PNGs:

```bash
cargo run --release -- --playthrough out/play          # the scripted route, numbered frames
cargo run --release -- --playthrough out/hud --hud     # the same, with the Rune HUD
cargo run --release -- --shots out/shots               # every scene's named shots
cargo run --release -- --seams out/seams               # the frames around every change of scene
cargo run --release -- --hud-tour out/tour             # one image per HUD element
```

`--by-word DIR` plays from lines on standard input, such as `walk 2; look 30 0; e`, and answers each
with a picture in DIR.

`--pace` plays the same route, drawing it as the window does, and prints how long the frames of each
scene take.

Captures render at High quality, whatever the machine, unless `--quality` and `--taa` ask for
another.

`--bake final` gives the light meant for screenshots. The [zones](src/zones/README.md) and
[links](src/links/README.md) guides list each scene's commands.

## Starting later

`--lap-two` starts on the second lap, `--pick 1` to `--pick 5` at one of its picks, the last of which
is its end in the greenhouse. `--reels 0..3` starts on the third lap, in the picture house, with so
many reels brought back. `--late 0..3` starts on the last lap, with so many constellations lit: in the
picture house once the film is over, or at Terminus. The whole park is loaded and goes on from there.

## How it is built

Each building is a separate Relic scene with its own coordinates, and so is each ride. A ride's
scene is swapped for the next building's at a moment when both show the same picture: inside a
bend of tube built into both, or behind a tram door that fills the view. The game steps on a fixed
tick with no clock or randomness, so the scripted playthrough replays exactly. Lighting is baked
by Relic's CPU path tracer into lightmaps and an irradiance volume. The HUD is a Rune view laid
over the Relic viewport in the same window. [ARCHITECTURE.md](ARCHITECTURE.md) explains each part.

[Architecture](ARCHITECTURE.md) · [Zones](src/zones/README.md) · [Links](src/links/README.md) ·
[Changelog](CHANGELOG.md) · [Security](SECURITY.md) · [Third-party notices](THIRD_PARTY_NOTICES.md)

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md); build, tests and clippy must
pass before a pull request.

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

# AGENTS.md

Canonical guidance for coding agents (and humans) contributing to `slidepark`. `CLAUDE.md` includes
this file via `@AGENTS.md`; keep durable repository rules here. Explanations live in
[ARCHITECTURE.md](ARCHITECTURE.md), the [zones guide](src/zones/README.md) and the
[links guide](src/links/README.md).

## Goal

A first-person walkthrough of a defunct water park built through four abandoned buildings on a
hillside at golden hour: observatory, slide, flooded Victorian greenhouse, slide, Art Deco
cinema, slide, brick tram depot, tram back up to the observatory. On the second lap the first slide
leads under the hill instead, to a hall of nine slides and three rooms that cannot be there, with a
pair of goggles that show every room as it was in August 1988. On the third lap the goggles show the
summer of 1936 instead, as a black-and-white film with guests who have no heads: the cinema as the
Picture House, and by rides through the film the Pier, the Hotel and the Miniature, each with a
missing reel to bring back. All those rooms are surreal but calm: lit and built as if they were
normal, never explained, and with no monsters, health or chases.

The work is judged on screenshots of the scripted playthrough: they should read as photographs of
a real, atmospheric place. That means real-world scale, textured PBR surfaces (no flat colours on
large surfaces), baked bounce light, motivated light sources, haze and shafts where light enters,
restrained grading, and frames that are neither blown out nor crushed. `refs/` holds concept
images as visual targets. The scene must be original; do not copy an existing game or demo.

## Layout

```text
src/main.rs        flags and modes (run with --help)
src/zone.rs        the zone contract; src/zones/ one building per file + registry (mod.rs)
src/links/         the rides: rails, tube builder, hillside, slides, tram, seams
src/world.rs       loading; src/bake.rs (+ bake/cache.rs) the light bake and its disk cache
src/game.rs        the game state machine; player.rs, interact*, puzzle.rs, title.rs, script.rs
src/assets.rs      textures and materials (+ assets/uv.rs metre-UV meshes, assets/normal.rs)
src/film.rs        the black-and-white film of 1936; every renderer is made through film::Stock
src/look.rs        the shared post-processing look; src/render.rs the headless render path
src/hud_state.rs   what the HUD shows; src/hud/ the Rune view
src/narrator.rs    the inner voice (+ narrator/: its lines, one file per lap)
src/audio.rs       sound (+ audio/: observe, director, mix, cue, out, zones, answers, passing,
                   winding, voices, reels, speech)
src/app/           window, shell, controls, captures, playthrough, seams, boot (web loading)
src/quality.rs     render quality presets, detection, governor
src/files.rs       the asset loader (disk or memory); src/web.rs the page's downloader
web/               the page, the shipped bakes (web/bake/) and the file list for the web build
assets/<area>/     textures, fonts and sounds, each folder with its SOURCES.md
refs/              concept images (not shipped)
```

## Commands

```bash
cargo run --release                                          # play: all zones, draft bake
cargo run --release -- --zone cinema                         # one zone only (fast start)
cargo run --release -- --playthrough out/play --zone cinema  # that zone's script, numbered PNGs
cargo run --release -- --playthrough out/hud --hud           # the whole route with the HUD
cargo run --release -- --shots out/final --bake final        # every named shot at final light
cargo run --release -- --seams out/seams                     # measure every change of scene
cargo run --release -- --hud-tour out/tour                   # every HUD element
cargo run --release -- --pace --bake final                   # frame times of every scene of the route
cargo run --release -- --export-web web                      # final bakes + file list for the web build
./scripts/web-build.sh out/web                               # the static browser site
cargo test --release && cargo clippy --release --all-targets -- -D warnings
```

Toolchain: Rust `1.99.1`, edition `2024` (`rust-toolchain.toml`). Do not pipe the binary's output
through `head`: the process stops at the closed pipe before it has written its images. Always
look at the PNGs you produce.

## Rules

1. **No `unsafe`** (`unsafe_code = "forbid"` in `Cargo.toml`) and no `unwrap` or `expect`
   outside tests: return errors with the path or name that failed.
2. **Stay in your area.** A zone's work stays in `src/zones/<name>.rs`, `src/zones/<name>/` and
   `assets/<name>/`; the rides' work in `src/links/` and `assets/links/`. Everything else is
   shared (`src/zone.rs`, `src/zones/mod.rs`, `src/world.rs`, `src/bake*`, `src/game.rs`,
   `src/app/`, `src/main.rs`, `Cargo.toml`, `assets/shared/`): change it only on purpose, for
   every zone at once.
3. **No new crates** without agreeing it first. Relic is pinned to one revision; engine changes
   are made in the engine repository, not worked around here. Read the engine's docs for the
   pinned revision rather than guessing API names.
4. **Determinism.** Everything that moves takes `dt` explicitly. No clocks and no global random
   source in game logic; use the deterministic hashes. A scripted run must replay exactly.
5. **State machines.** Multi-phase behaviour (game modes, the title, carrying, rides) is one
   `enum` whose variants hold only phase-valid data, stepped by one function, never clusters of
   booleans.
6. **Nothing costly in the frame.** No file access, mesh building or texture creation after a
   zone's `build` returns; `animate` closures do not allocate. Sound decodes everything at
   start-up.
7. **Provenance.** Record the source and licence of every asset in its folder's `SOURCES.md`.
   `cache/` and `out/` are git-ignored; never commit them.
8. **Public repository.** No secrets, personal names or addresses, local home paths, hostnames or
   private session notes in tracked files.

## Budgets

60 fps at 1600x900 on an Apple M-series laptop:

- under 400 draw calls and 1.5 million triangles in view (`--playthrough` prints both for every
  screenshot; F1 shows them in the window);
- at most 3 shadow-casting lights and 1 planar reflector per scene;
- under 300 MB of textures per zone, at 1024 to 2048 px each;
- at most 65,535 vertices per mesh;
- Rust files under about 600 lines: split into submodules.

## Definition of done

- `cargo build --release`, `cargo test --release` and
  `cargo clippy --release --all-targets -- -D warnings` pass with no warnings. `cargo test`
  plays the full route, so a stuck script fails it.
- For visual work, the relevant `--playthrough` and `--shots` runs finish without warnings and you
  have looked at every PNG at `--bake final`. For a ride, `--seams` shows no visible change.
- Every large surface has a textured material at real-world scale. No frame is blown out or
  crushed, no light leaks, no z-fighting, no floating props, no visible end of the world.
- The player can walk from `spawn` and from `arrival` to the slide mouth, cannot leave the zone
  or get stuck, and cannot see outside the built set from anywhere reachable.
- The windowed game holds 60 fps in the zone (`--zone <name>`, F1 for the statistics).
- User-visible changes are recorded under `[Unreleased]` in [CHANGELOG.md](CHANGELOG.md).

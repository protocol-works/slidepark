# Contributing to slidepark

Bug reports, fixes, docs and new detail in the park are all welcome. By participating you agree to
follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## Getting started

slidepark targets **Rust 1.99.1** (edition 2024), pinned in `rust-toolchain.toml`.

```bash
git clone https://github.com/<you>/slidepark.git
cd slidepark
cargo run --release
```

[ARCHITECTURE.md](ARCHITECTURE.md) maps the code. [AGENTS.md](AGENTS.md) holds the rules, for
people as much as for agents: no `unsafe`, explicit `dt`, nothing costly in the frame, every asset
with a recorded source. The [zones](src/zones/README.md) and [links](src/links/README.md) guides
explain how a building or a ride is built.

## Workflow

1. **Discuss first** for anything non-trivial: open or comment on an issue so the design is agreed
   before you invest time. That includes new dependencies and new assets from outside the project.
2. **Branch** from `main` in your fork (`feat/cinema-balcony`, `fix/depot-collider`).
3. Make focused commits, with tests for the behaviour you change.
4. **Run the checks:**

   ```bash
   cargo test --release && cargo clippy --release --all-targets -- -D warnings
   ```

   `cargo test` plays the whole scripted route without a GPU.
5. For visual changes, render the scene headlessly at `--bake final` and look at every frame
   (see the [zones guide](src/zones/README.md)). Attach a screenshot to the pull request.
6. Add a line under `[Unreleased]` in [CHANGELOG.md](CHANGELOG.md) for any user-visible change.
7. Open a pull request against `main`.

## Commit messages

[Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/):

```text
feat(cinema): add the balcony stair
fix(links): close the gap at the greenhouse seam
docs: explain the bake cache key
```

Scopes are a zone name (`observatory`, `greenhouse`, `cinema`, `depot`) or an area (`links`,
`hud`, `audio`, `game`, `bake`).

## Bugs and features

Open an issue on [GitHub](https://github.com/protocol-works/slidepark/issues). For bugs, include
your OS, GPU and driver, Rust version, the command you ran and, for visual problems, a screenshot.
Report security issues privately; see [SECURITY.md](SECURITY.md).

## License

slidepark is dual-licensed under [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your
option. Unless you explicitly state otherwise, any contribution intentionally submitted for
inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as
above, without any additional terms or conditions.

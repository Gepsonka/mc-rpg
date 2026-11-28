# Dev setup and dev loop

> Status 2026-11-28 (spike 01): the loop below is documented from
> https://playhorizon.dev/docs but **not yet runnable on this machine** —
> Rust is not installed and `horizon-rust/horizon` (tool install, SDK,
> book) returns 404. Steps marked BLOCKED need the repo back and install
> approval. See `docs/spikes/01-tooling.md` for the evidence.

## Prerequisites

- Your own copy of Minecraft: Java Edition 26.3 (Horizon builds its game
  files from it; it contains no Mojang code or assets).
- The Horizon launcher with an instance. This repo uses a throwaway
  instance named `mcrpg-spike` (created with
  `horizon-launcher instance create "mcrpg-spike"`); never develop
  against the real play instance.
- Rust 1.95 or newer — BLOCKED (nothing installed yet).
- `cargo-horizon-mod` — BLOCKED:
  `cargo install --locked --git https://github.com/horizon-rust/horizon cargo-horizon-mod`
  (fails while the repo 404s; rerun to update it later).
- A native mod is compiled by the launcher with its own portable Rust
  (`horizon-launcher rust install`), not your system Rust — BLOCKED
  (multi-hundred-MB download; needs approval even after the repo returns).

## New mod

```bash
cargo horizon-mod new my-blocks                  # content mod (data only)
cargo horizon-mod new greeter --template native  # native code mod
cargo horizon-mod new greeter --template wasm    # WebAssembly code mod
```

`new` pins the mod to the current Nightly build and fetches its SDK into
`.horizon/sdk/` — keep `.horizon/` and `target/` out of git; after a
fresh clone run `cargo horizon-mod check` in the project to fetch it again.

## Dev loop

Content mod (no compiler involved): put `--dev-mod "<path-to-mod>"` in
the launcher's Settings → Game arguments (or `horizon-launcher game-args`
shows the current value), press Play, and start the game again after each
edit. Read `logs/latest.log` in the game folder — a file the game can't
read is logged and skipped. (`--dev-mod` is a game argument, not a
launcher flag.)

Code mod, native: `horizon-launcher prepare --version <version>` once
(or "Prepare & play"), then after each edit
`horizon-launcher native-build <mod folder> --instance "mcrpg-spike" --trust-native-code`.
Only ever pass `--trust-native-code` for our own code. A failed build's
compiler output is in the build log.

Code mod, WebAssembly: `cargo horizon-mod build --wasm` (first build
installs the pinned Rust through rustup — needs approval), then copy
`target/horizon-mod/<id>.hmod` into the game folder's `horizon-mods/`
and add `mod.<id>:true` to `horizon-mods.txt`.

## Checks (per mod folder)

```bash
cargo horizon-mod check                            # package rules + cargo check vs pinned SDK
cargo horizon-mod check target/horizon-mod/<id>.hmod   # what the registry runs (no code executed)
cargo horizon-mod fits                             # still fit the current Nightly? (good for CI)
cargo horizon-mod update                           # move the pin to a newer build
cargo horizon-mod hooks <text>                     # offline hook search in the pinned build
cargo test                                         # unit tests; mod_api::testing::FakeHost for game code
```

`review.sh --only static` runs fmt, clippy and `check` per mod;
`--only tests` runs `cargo test` and `build` (`--wasm` where the manifest
has a `[wasm]` table). Spike 01 found no difference between these checks
and the documented commands.

## Sharing and publishing

`cargo horizon-mod build` packs the mod into
`target/horizon-mod/<id>.hmod` (flat zip: manifest, `assets/`, `data/`,
plus `Cargo.toml` + `src/` for code mods, `mod.wasm` for wasm). A
`.hmod` carries only its own source — a path dependency on a sibling
folder does not travel (see spike 01 for the sharing recommendation).
Publish via a pull request on `horizon-mods` with the file linked from
your own repo's release (the registry re-runs `check` and reviews every
mod; native code gets a security review).

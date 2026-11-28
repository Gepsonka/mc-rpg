# Dev setup and dev loop

> Status 2026-11-28 (spike 01): the loop below is documented from
> https://playhorizon.dev/docs but **not yet runnable on this machine** —
> `horizon-rust/horizon` (tool install, SDK, book) returns 404.
> Update: the maintainer has since installed Rust 1.100.1 and the
> Microsoft C++ Build Tools on this machine (maintainer-reported, not
> agent-verified); `cargo-horizon-mod` is still not installable while the
> repo 404s. See `docs/spikes/01-tooling.md` for the evidence.
>
> Step tags: VERIFIED ran on this machine and produced the quoted
> result. NOT RUN documented on the docs site but never executed here.
> BLOCKED cannot run until the noted unblock. DOCUMENTED background
> knowledge from the docs, not a command.

## Verified so far (spike 01)

- VERIFIED — `horizon-launcher --help` shape (38 subcommands, 39 with the
  built-in `help`; the API-glance docs page says 46), and the `--help` of `native-build`, `rust`,
  `instance`, `game-args`, `mods`, `versions`, `server`, `prepare`.
- VERIFIED — `instance create "mcrpg-spike"` + `instance list` (throwaway
  instance exists; never develop against the real play instance).
- VERIFIED — `game-args` (read) → `No extra game arguments.`
- VERIFIED — `rust status` → portable Rust 1.99.1 not installed, and
  this computer can link the game.
- VERIFIED — `versions --installed` → `nightly-2026-11-22-f1bb66f prepared`.
- NOT RUN — everything that builds or starts the game: `--dev-mod`,
  `native-build`, `build --wasm`, `check`, `fits`, `hooks`, `prepare`,
  `play`, `server`.

## Prerequisites

- DOCUMENTED — your own copy of Minecraft: Java Edition 26.3 (Horizon
  builds its game files from it; it contains no Mojang code or assets).
- VERIFIED — the Horizon launcher with an instance (`mcrpg-spike`, created
  as above).
- maintainer-reported, not verified by this spike — Rust 1.95 or newer
  (nothing was installed by the agent; the maintainer reports 1.100.1
  plus the C++ Build Tools now present). The only remaining blocker is
  `cargo-horizon-mod` below.
- BLOCKED — `cargo-horizon-mod`:
  `cargo install --locked --git https://github.com/horizon-rust/horizon cargo-horizon-mod`
  (fails while the repo 404s; rerun to update it later).
- BLOCKED — the launcher's own portable Rust for native mods
  (`horizon-launcher rust install`), a multi-hundred-MB download needing
  approval even after the repo returns.

## New mod — NOT RUN

```bash
cargo horizon-mod new my-blocks                  # content mod (data only)
cargo horizon-mod new greeter --template native  # native code mod
cargo horizon-mod new greeter --template wasm    # WebAssembly code mod
```

DOCUMENTED — `new` pins the mod to the current Nightly build and fetches
its SDK into `.horizon/sdk/`; keep `.horizon/` and `target/` out of git.
After a fresh clone, run `cargo horizon-mod check` in the project to
fetch the SDK again.

## Dev loop — NOT RUN

Content mod (no compiler involved): put `--dev-mod "<path-to-mod>"` in
the launcher's Settings → Game arguments, press Play, and start the game
again after each edit. Read `logs/latest.log` in the game folder — a
file the game can't read is logged and skipped. DOCUMENTED: `--dev-mod`
is a game argument, not a launcher flag.

Code mod, native: `horizon-launcher prepare --version <version>` once
(or "Prepare & play"), then after each edit
`horizon-launcher native-build <mod folder> --instance "mcrpg-spike" --trust-native-code`.
Only ever pass `--trust-native-code` for our own code. A failed build's
compiler output is in the build log.

Code mod, WebAssembly: `cargo horizon-mod build --wasm` (the first build
installs its pinned Rust through rustup — needs approval), then copy
`target/horizon-mod/<id>.hmod` into the game folder's `horizon-mods/`
and add `mod.<id>:true` to `horizon-mods.txt`.

## Checks (per mod folder) — NOT RUN

```bash
cargo horizon-mod check                            # package rules + cargo check vs pinned SDK
cargo horizon-mod check target/horizon-mod/<id>.hmod   # what the registry runs (no code executed)
cargo horizon-mod fits                             # still fit the current Nightly? (good for CI)
cargo horizon-mod update                           # move the pin to a newer build
cargo horizon-mod hooks <text>                     # offline hook search in the pinned build
cargo test                                         # unit tests; mod_api::testing::FakeHost for game code
```

DOCUMENTED: the WebAssembly `check` needs Rust's
`wasm32-unknown-unknown` target (`rustup target add
wasm32-unknown-unknown`). `review.sh --only static` runs fmt, clippy and
`check` per mod; `--only tests` runs `cargo test` and `build` (`--wasm`
where the manifest has a `[wasm]` table). Spike 01 found no difference
between these checks and the documented commands.

## Sharing and publishing — DOCUMENTED

`cargo horizon-mod build` packs the mod into
`target/horizon-mod/<id>.hmod` (flat zip: manifest, `assets/`, `data/`,
plus `Cargo.toml` + `src/` for code mods, `mod.wasm` for wasm). A
`.hmod` carries only its own source — a path dependency on a sibling
folder does not travel (see spike 01 for the sharing recommendation).
Publish via a pull request on `horizon-mods` with the file linked from
your own repo's release (the registry re-runs `check` and reviews every
mod; native code gets a security review).

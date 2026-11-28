# Spike 01: Tooling, dev loop and shared code

Date: 2026-11-28. Machine: Windows 11, Git Bash. Launcher installed with
Horizon `nightly-2026-11-22-f1bb66f` (prepared). No Rust toolchain.
Experiments (unbuilt, unchecked — see why below): `01-tooling/`.

## Verdicts

### 1. Can `cargo-horizon-mod` be installed here? — No (blocked)

How verified: `which cargo rustc rustup cargo-horizon-mod` → all missing;
`cargo --version` / `rustc --version` → not found. The documented install is

```powershell
cargo install --locked --git https://github.com/horizon-rust/horizon cargo-horizon-mod
```

(Rust 1.95+ required, per the "Make a mod" docs page), but
`https://github.com/horizon-rust/horizon` returns **HTTP 404**
(verified once with `curl -sI`, 2026-11-28, as instructed — not repeated).
So both prerequisites fail at once: no Rust, and the repo the tool
installs from is gone. The companion `horizon-rust/horizon-mods` registry
repo 404s the same way (publish path also blocked, see Q3).

What is present and verified read-only:

- `horizon-launcher.exe --help` works (launcher has 40+ commands).
- `horizon-launcher rust status` → `Rust 1.99.1 is not installed
  (horizon-launcher rust install). This computer can link the game.`
  The launcher's portable Rust is a separate install from system Rust.
- `horizon-launcher versions --installed` → `nightly-2026-11-22-f1bb66f prepared`.
- `horizon-launcher instance list` works; created the throwaway
  `mcrpg-spike` instance (`instance create "mcrpg-spike"`), which holds
  only an `options.txt` — real game data untouched, game never started.
- `horizon-launcher game-args` (read) → `No extra game arguments.`

Needs (from docs): Rust 1.95+ (only to install the tool), the launcher
with an instance (to play), and — for `prepare` only — Java 25 plus a
played-once copy of Minecraft: Java Edition 26.3.

Blockers (need user approval / upstream fix — orchestrator asks the user):

1. Install system Rust (e.g. rustup) — blocked by hard rule 1 (no installs).
2. `horizon-rust/horizon` must be reachable again (or a mirror published);
   until then the install command, the modding book, `cargo horizon-mod
   hooks`, the SDK rustdoc, and the server install script all fail.

Cheapest next step: wait for / request repo access, then
`rustup` → install command above → `cargo horizon-mod new` (fetches the
SDK into `.horizon/sdk/`) in this order; each step is independently
verifiable.

### 2. Build and run hello-world mods — Could not verify (blocked)

No part of the build-and-run loop could be executed: every build command
needs the missing tool, and every run command needs starting the game
(forbidden: sign-in rule, do-not-start rule). What was done instead:

- Verified the launcher-side commands exist with the documented shape:
  `native-build [FOLDER] --instance --version --trust-native-code`
  (plus `--server-output`, `--back-up-worlds`, `--profile`), `prepare
  --minecraft/--download/--version`, `rust status/install/remove`,
  `instance create/list`, `game-args`.
- Created the `mcrpg-spike` instance (empty; listed to confirm).
- Wrote minimal hello-world sources under `01-tooling/` (content item +
  code greeter) copied from the docs, clearly marked unbuilt.

Exact commands as documented (docs site, 2026-11-28), for `docs/dev-setup.md`:

```bash
cargo horizon-mod new my-blocks                    # content mod
cargo horizon-mod new greeter --template native   # native code mod
cargo horizon-mod new greeter --template wasm      # WebAssembly code mod
cargo horizon-mod hooks block break                # offline hook search (pinned SDK)

# Dev loop, content mod: launcher Settings -> Game arguments:
--dev-mod "/path/to/ruby"                          # then press Play; clear when done
cargo horizon-mod run --game <path>                # alternative with self-built client

# Share a content mod (no compiler involved):
cargo horizon-mod build                            # -> target/horizon-mod/<id>.hmod
cargo horizon-mod check target/horizon-mod/<id>.hmod

# Native mod, per instance (launcher compiles with its own Rust):
horizon-launcher prepare --version <version>       # or "Prepare & play" in the UI
horizon-launcher native-build . --instance "My Instance" --trust-native-code

# WebAssembly mod (needs rustup wasm32-unknown-unknown target, first build):
cargo horizon-mod build --wasm
# then copy target/horizon-mod/<id>.hmod into the game folder's
# horizon-mods/ and add the line "mod.<id>:true" to horizon-mods.txt

cargo horizon-mod update                           # move pin to a newer build
cargo horizon-mod fits                             # does the mod fit the current Nightly?
```

Corrections to repo lore: `--dev-mod` is a **game** argument (Game
arguments field), not a launcher CLI flag (`horizon-launcher --help` has
no such flag). `horizon-mods.txt` + `horizon-mods/` confirmed by the
"Content mods" page. A WebAssembly build "installs its pinned Rust
through rustup the first time" — i.e. the wasm path also triggers a
(download) install, so it needs the same approval as system Rust.

Commands run under the spike allowance: only `instance create
"mcrpg-spike"` (plus read-only `--help`/`list`/reads). `prepare`,
`native-build`, `mods install`, and `rust install` were NOT run (large
downloads); `play`/`server` were NOT run (sign-in / do-not-start rules).
`--trust-native-code` was never passed.

### 3. CI or headless — Partly (CI-shaped, but unrunnable today)

- Static checks look CI-suitable **in principle**: `cargo horizon-mod
  fits` is explicitly documented for "a mod's own scheduled CI";
  `cargo horizon-mod check` has `--json` "for scripts"; the registry runs
  the same `check` on the submitted file (size, SHA-256, manifest,
  content — "without running any code"). Content `build`/`check` need no
  compiler and, per docs, no game install. **But none of this was
  executed** — the tool is uninstallable — so: Could not verify in practice.
- Running the game headless is **No**: the launcher "starts the game only
  while [a Microsoft] account [owning Java Edition] is signed in" (FAQ);
  sign-in is forbidden by the spike rules, and the client needs a GPU
  (wgpu) anyway.
- A headless dedicated server exists (`horizon-server init/start/status/
  cmd/logs ...`, "for a VPS or a headless machine"), and a vanilla
  server folder works as-is — but its install script downloads from the
  same unreachable GitHub repo, it needs prepared game files + EULA
  acceptance, and "No Docker image is published. You can build one from
  the repository." Blocked the same way. `horizon-ctl` (96 commands)
  "comes with the game" — no such binary on this machine; it needs a
  running game anyway. Not attempted (would mean starting game code).

Fallback for now: CI can at most assert "toolchain installable" (fails
today); real check/build/run jobs unblock with Q1. No GPU is needed for
`check`/`build`/`fits` per docs.

### 4. Sharing code between mods — Could not verify; recommendation given

The `.hmod` layout is confirmed from the "manifest" docs page: a flat zip
with `horizon-mod.toml`, `assets/`, `data/`, plus for code mods
`Cargo.toml`, `src/…`, `mod.wasm` — no sibling folders. So a path
dependency on a sibling folder indeed does not travel (architecture doc's
claim holds). `Cargo.toml` "depends on horizon-mod-api in
`.horizon/sdk/`, never on the game's own crates"; `native-lock`
generates the registry-only `Cargo.lock`. None of the three options
(published crate, git dependency, deliberate duplication) could be
tested — no cargo, no registry access.

Recommendation (provisional, cheapest-first): **deliberate duplication
of the tiny stable enums** (rarity/element ids), because the contracts
are data-first anyway (item tags such as `rpg:rarity/rare`, string ids) —
most consumers never need shared Rust types. Guard the copies with a
conformance test. Revisit a shared crate only when two mods need shared
*logic*; then prefer a **published crate** over a git dependency (the
registry story — public source, `native-lock`, reviewer-readable
versions — fits crates.io; git deps assume player build-time network).
The exact test to run once unblocked: pack one `.hmod` per option, run
`native-lock`, build via the launcher both online and offline, and submit
a trial `check`.

### 5. Optional dependencies in practice — Partly

Manifest semantics **Confirmed** from the "manifest" docs page:
`[dependencies] base = "^1.2"`, `extra = { version = "^2", optional =
true }`; "a missing required mod, a version that doesn't match, or a
cycle stops the game from loading the mods, with the reason." What
"Dependencies between mods" (sides, load order) and "call another mod"
do at runtime lives in the modding book — unreachable (repo 404) — and
no SDK rustdoc exists here (`new` can't fetch `.horizon/sdk/`). So the
runtime half (presence check + documented fallback, no crash without the
partner) is **unverified**; it is the subject of the later cross-mod-call
spike (roadmap M0.8), which should build two toy mods once Q1 unblocks.
The architecture doc's rule (optional + runtime check + fallback) stands
as the design to test.

### 6. Dev setup + orchestrate checks

- `docs/dev-setup.md` written from the above (documents the loop, marks
  each step verified-vs-blocked).
- `review.sh` checked against the docs: `cargo horizon-mod check` per mod
  dir, `build` vs `build --wasm` keyed on the `[wasm]` table, and
  `fmt`/`clippy`/`test` per crate all match documented behaviour. **No
  skill change proposed** — the only broken assumption is the install
  prerequisite itself (`cargo install --git …` 404s), which no script
  edit can fix.

## Anything missing from the Horizon mod API

None identified at API level in this spike — the modding book and SDK
rustdoc (where API gaps would show) are unreachable, so no audit was
possible. The gaps found are distribution, not API surface: the
`horizon-rust/horizon` repo 404 (breaks tool install, SDK fetch, book,
server install script) and no published Docker image. No `mod API:` issue
titles proposed; the later spikes (items, entities, rendering, UI,
worldgen, hooks, cross-mod calls) own the API-gap search.

## Licence note (for feasibility constraint 5)

The docs still disagree: the FAQ page says MIT; the site footer (and by
reference "How Horizon is built") says new work is LGPL-3.0-or-later
(pre-move code stays MIT). Unresolvable while the repo is unreachable —
constraint stands.

## Files changed

- `docs/spikes/01-tooling.md` (this file)
- `docs/spikes/01-tooling/{README.md,hello-content/…,hello-code/…}`
  (unbuilt hello-world examples)
- `docs/dev-setup.md` (dev loop: verified steps vs blocked steps)
- `docs/feasibility.md` (tooling rows updated — see diff)

## Checks

- `which cargo rustc rustup cargo-horizon-mod` → all missing (Q1 evidence)
- `horizon-launcher --help`, `native-build --help`, `rust --help`,
  `rust status`, `instance --help`, `instance create/list`,
  `game-args`, `game-args --help`, `mods --help`, `versions --help`,
  `versions --installed`, `server --help`, `prepare --help` → all read
  or allowance-covered; outputs quoted above
- `curl -sI https://github.com/horizon-rust/horizon` → `HTTP/1.1 404
  Not Found` (one check, not repeated)
- `curl -s https://playhorizon.dev/docs/<page>` for make-a-mod,
  mod-manifest, mod-code, content-mods, test-a-mod, publish-a-mod, apis,
  faq, hosting, agents (+ 404-probes) → bodies extracted, commands above
  quoted from them
- `cargo fmt/clippy/test`, `cargo horizon-mod check/build`:
  NOT RUNNABLE (no toolchain; forbidden installs) — stated, not faked
- `git status` clean at the end; no processes started; /tmp scratch
  (`hz-*`) removed

## Open questions

- None for the orchestrator beyond the blockers: (a) approve Rust +
  launcher-toolchain installs when the user is ready; (b) upstream
  `horizon-rust/horizon` access restores tool, book, SDK, server script.
  Cheapest next step is (b), then (a) — both outside this session's rules.

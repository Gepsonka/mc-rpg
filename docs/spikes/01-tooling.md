# Spike 01: Tooling, dev loop and shared code

> Update (2026-11-28, after the agent run): the maintainer installed
> Rust 1.100.1 and the Microsoft C++ Build Tools on this machine, so the
> "no Rust toolchain" part of Q1 below is outdated. `cargo-horizon-mod`
> is still not installable — `github.com/horizon-rust/horizon` still
> returns 404 — and no build was tested.

Date: 2026-11-28. Machine: Windows 11, Git Bash. Launcher installed with
Horizon `nightly-2026-11-22-f1bb66f` (prepared). No Rust toolchain at spike time.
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
(verified once with `curl -sI`, 2026-11-28). Re-checked the same day:
the `horizon-rust` org page and the GitHub API record for the repo both
return 404; the crates.io API answered 403 to a bare HEAD request for
`cargo-horizon-mod` (inconclusive — it neither confirms nor denies a
published crate). So both prerequisites fail at once: no Rust toolchain
at the time, and the repo the tool installs from is gone. The companion
`horizon-rust/horizon-mods` registry repo 404s the same way (publish
path also blocked, see Q3).

What is present and verified read-only:

- `horizon-launcher.exe --help` works (38 subcommands listed, 39 with the
  built-in `help`; the "APIs at a glance" docs page says 46).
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

Blockers and the order to clear them: see "Blockers and next steps" at
the end (each blocker is stated once, there).

### 2. Build and run hello-world mods — Could not verify (blocked)

No part of the build-and-run loop could be executed: every build command
needs the missing tool, and every run command needs starting the game
(starting it needs a signed-in account owning Java Edition, and running
it was out of scope for this spike). The exact commands live in one
place — `docs/dev-setup.md`, where every step is tagged VERIFIED, NOT
RUN, BLOCKED or DOCUMENTED — and are not repeated here. What was done
instead:

- Verified the launcher-side commands exist with the documented shape:
  `native-build [FOLDER] --instance --version --trust-native-code`
  (plus `--server-output`, `--back-up-worlds`, `--profile`), `prepare
  --minecraft/--download/--version`, `rust status/install/remove`,
  `instance create/list`, `game-args`.
- Created the `mcrpg-spike` instance (empty; listed to confirm).
- Wrote minimal hello-world sources under `01-tooling/` (content item +
  code greeter) copied from the docs, clearly marked unbuilt.

The build and run commands below are NOT RUN (the VERIFIED items above
are read-only `--help`, `list` and `read` outputs).

Notes from the `--help` outputs and docs:

- `--dev-mod` is a **game** argument (Game arguments field), not a
  launcher CLI flag (`horizon-launcher --help` has no such flag).
  `horizon-mods.txt` + `horizon-mods/` confirmed by the "Content mods"
  page.
- A WebAssembly build "installs its pinned Rust through rustup the first
  time" — the wasm path also triggers a download install, so it needs
  the maintainer's approval like any install.
- Untried alternatives visible in `horizon-launcher --help`:
  `developer-install` (a local unsigned developer build from a trusted
  checkout) and `import-build` (install a game program built on a fork's
  Actions). Neither was attempted.
- Whether a hand-written `[native]` table could skip `cargo-horizon-mod`
  is not stated in the docs read (the `[native]` table is described only
  as written by `new`).

Commands actually run: only `instance create
"mcrpg-spike"` (plus read-only `--help`/`list`/reads). `prepare`,
`native-build`, `mods install`, and `rust install` were NOT run (large
downloads); `play`/`server` were NOT run (out of scope, see above).
`--trust-native-code` was never passed.

### 3. CI or headless — Partly (static checks are CI-shaped in principle; the headless game run Could not verify)

- Static checks look CI-suitable **in principle**: `cargo horizon-mod
  fits` is explicitly documented for "a mod's own scheduled CI";
  `cargo horizon-mod check` has `--json` "for scripts"; the registry runs
  the same `check` on the submitted file (size, SHA-256, manifest,
  content — "without running any code"). Content `build` involves no
  compiler and `check` runs no mod code (docs); whether either runs
  without a game install is expected but unverified. **But none of this
  was executed** — the tool is uninstallable — so: Could not verify in
  practice.
- Running the game headless **Could not verify**: the launcher "starts the game only
  while [a Microsoft] account [owning Java Edition] is signed in" (FAQ);
  signing in was out of scope for this spike, and the client renders with
  wgpu (whether it strictly needs a GPU was not verified here).
- A headless dedicated server exists (`horizon-server init/start/status/
  cmd/logs ...`, "for a VPS or a headless machine"), and a vanilla
  server folder works as-is — but its install script downloads from the
  same unreachable GitHub repo, it needs prepared game files + EULA
  acceptance, and "No Docker image is published. You can build one from
  the repository." Blocked the same way. `horizon-ctl` (96 commands)
  "comes with the game" — no such binary on this machine; it needs a
  running game anyway. Not attempted (would mean starting game code).

Fallback for now: CI can at most assert "toolchain installable" (fails
today); real check/build/run jobs unblock with Q1. Whether
`check`/`build`/`fits` need a game install or a GPU is expected but
unverified — the docs only say content `build` involves no compiler and
`check` runs no mod code.

### 4. Sharing code between mods — Could not verify; recommendation given

The `.hmod` layout is confirmed from the "manifest" docs page: a flat zip
with `horizon-mod.toml`, `assets/`, `data/`, plus for code mods
`Cargo.toml`, `src/…`, `mod.wasm` — no sibling folders. So a path
dependency on a sibling folder indeed does not travel (architecture doc's
claim holds). `Cargo.toml` "depends on horizon-mod-api in
`.horizon/sdk/`, never on the game's own crates". The `native-lock`
subcommand ("Generate the registry-only Cargo.lock for one native mod")
appears in the `horizon-launcher --help` output, not in the docs pages
read. None of the three options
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

## Blockers and next steps

Each blocker is stated once, here (Q1–Q6 give the evidence).

1. `horizon-rust/horizon` reachable again (or a mirror published):
   unblocks the tool install, the SDK fetch, the modding book, and the
   server install script.
2. Maintainer-approved installs: system Rust (the maintainer reports
   1.100.1 plus the C++ Build Tools now present) and the launcher's
   portable Rust (`rust install`, a multi-hundred-MB download).
3. Then, in order: `cargo install …` → `cargo horizon-mod new` (fetches
   the SDK into `.horizon/sdk/`) → `check`/`build` the `01-tooling/`
   examples → `native-build` for `mcrpg-spike`. Each step is
   independently verifiable; pass `--trust-native-code` only for our own
   code.

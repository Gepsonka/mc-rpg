# Spike 01 experiments

Hello-world mods for spike 01 (see `../01-tooling.md`). They are
**unbuilt and unchecked**: the tool that builds them
(`cargo-horizon-mod`, from the unreachable `horizon-rust/horizon` repo)
could not be installed, and nothing was installed without the
maintainer's approval. They show the intended file layout, taken from the docs site
(2026-11-28), so the next step after the toolchain is unblocked is
exactly: install the tool, `new`, copy these files in, `check`, `build`.

- `hello-content/` — content mod (data only, no compiler needed).
  Manifest plus one item (`spike_hello:hello_gem`, a diamond template at
  `uncommon` rarity) and its name. Models, textures, recipes and loot
  follow vanilla 26.3 data-pack / resource-pack formats per the
  "Content mods" docs page; they are omitted here, not guessed.
- `hello-code/` — code mod (native and WebAssembly share this source).
  Manifest without the tool-written `[native]`/`[wasm]` table, plus the
  documented greeter `src/lib.rs`. There is no `Cargo.toml` because
  `cargo horizon-mod new --template native` generates it (depending on
  `horizon-mod-api` in `.horizon/sdk/`).

Nothing here goes under `mods/`. The real hello-world, built and run,
is future work once the blockers in `../01-tooling.md` are cleared.

# Spike 05 sketches

The four folders here are illustrations for `../05-client-ui.md`, not
real mods. They were read against the fork snapshot's SDK names but
never built and never checked with `cargo horizon-mod check`.

Their manifests are fork-format only and NOT valid for the official
0.2 API: they use `api = "0.1"` / `"0.3"`, `side = "client"` /
`"server"`, and `capabilities` / `experimental` lists copied from the
snapshot's examples. The official content-mods page
(`https://playhorizon.dev/docs/content-mods`) says a manifest's `api`
is exactly `"0.2"`, documents `capabilities = ["registries"]`, and
refuses unknown keys — so these files must be rewritten from the
official SDK (`.horizon/sdk/`) once it is reachable, before anything
is built from them. The per-file test plan is section "Test plan" in
`../05-client-ui.md`.

Stubs (marked `STUB` in the sources): `rune-table-server` stands in
mastery storage with a fixed map, the player position with
`(0, 64, 0)`, and inventory ownership with `true`; `skill-bar` holds
a static demo view instead of network-fed timers. Nothing in these
folders is wired to real game state.

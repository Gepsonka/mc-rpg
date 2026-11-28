# Spike 04: Client rendering and 3D effects

Date: 2026-11-28. Question: what can `rpg_fx` use for a different visual
effect per rune combination on held items, in the blocky style?

Sources and their API versions (they differ — every finding below says
which one it comes from):

- Official docs site, `https://playhorizon.dev/docs` (current, mod API
  `0.2`), fetched 2026-11-28. The deep references (modding book,
  `horizon-mod-api` rustdoc) live in `github.com/horizon-rust/horizon`,
  which still returns **HTTP 404** (verified with `curl -s -o /dev/null
  -w "%{http_code}"` on 2026-11-28). The Shader API reference page body
  also fails to load ("This page couldn't be loaded from GitHub just
  now. Read it there: docs/api/shaders.md").
- Third-party snapshot `Qwerner88880/horizon-game`, commit `b98aa12`
  (2026-10-29), read-only at
  `C:/Users/molna/Documents/mc-rpg-mod-refs/horizon-fork`. Its mod API
  is the WIT package `horizon:mods@0.1.0`
  (`crates/horizon-mod-sdk/wit/horizon.wit`, generated reference
  `docs/api/mods-reference.md`, guides `docs/api/mods.md`,
  `docs/mods.md`, `docs/api/shaders.md`,
  `docs/api/shaders-reference.md`, `docs/shaders.md`,
  `docs/resource-packs.md`, example mods
  `crates/horizon-mod-sdk/examples/`, example content mod
  `crates/horizon-mod-sdk/examples/ruby-content`). **A fork-only finding
  is at best "Likely": present in the snapshot, not confirmed against
  the official 0.2 API.**

Nothing was built or run: the findings are from reading docs, the WIT
interface, the example sources and the asset loader, plus `curl`
against the docs site. File:line citations below are in the fork
unless marked "official docs".

## Verdicts

### 1. What client drawing API exists: held-item hooks, world-space drawing, custom particles, trails? — Partly

A client mod in the fork snapshot draws **2D HUD shapes only**. The
`render` capability (`experimental = ["render"]`, game draws with its
own renderer, "a mod never supplies shader code") offers: `set-hud`
(up to 1024 fills/quads/sprites/item-icons/text, over the hotbar,
under chat and screens, hidden with F1), `set-corner`/`clear-corner`,
`gui-size`, `text-width`, `frame-stats`, `shake` (camera, scaled by the
player's Distortion Effects option), `set-zoom`, `set-minimap`,
`set-far-terrain` (`docs/api/mods-reference.md:459-593`,
`crates/horizon-mod-sdk/wit/horizon.wit:278-360`). There is **no
world-space drawing for client mods** in the snapshot: no lines,
boxes, billboards, particles, trails or held-item hooks. `render
(world)` — "world-space lines, boxes and billboards, beside the HUD
shapes `render` has" — is listed under **Planned interfaces**, "as in
[mods.md](mods.md#planned-interfaces)" (`docs/mods.md:110-127`).
`input.held()` reports only the main hand's item id, count and hotbar
slot (`wit:255`), and `claim-items` only reroutes the use button
(`wit:212-277`). The first-person hand renderer has no mod hook
(`crates/horizon-client/src/game/hand.rs`, `item_draw.rs`: no mod/hook
references in the hand path).

World-space visuals in the snapshot are **server-mod-only**
(`api = "0.3"`, experimental): `displays` (block/item/text display
entities, `show`/`show-item`/`move`/`hide`/`ride`) and `effects`
(particles + sounds as server packets, so Horizon and vanilla clients
both see them) (`mods-reference.md:1051-1090, 1567-1600`;
`docs/mods.md:800-855, 961-996`). Items, trails and vibrations are
explicitly **not sent** by `spawn-particle`.

Official docs (0.2) confirm only the direction: the Mod-code page lists
"Draw, play sounds, read keys" under "Client, rendering and sound";
the full hook list is in the unreachable book/rustdoc.

Fallback: screen-space HUD shapes for icon-like extras; real
in-world effects must come from the server side (questions 2, 6).

### 2. Can effects be attached to an item model and driven by per-item data? — No (directly); Partly (via workarounds)

There is **no API that attaches anything to a held-item model**:
`displays.ride` carries a display only on one of the mod's own mobs,
never on a player or an item (`mods-reference.md:1088`: "ride the
mod's mob `entity`"; an error otherwise). No first-person-hand attach
exists either (see Q1).

Per-item data exists **server-side only**: `item-hooks.set-data`
stores up to 4 KiB of the mod's own bytes on one claimed stack, "saved
with the stack, in its components", only during server hooks, and a
stack carrying data must keep count 1
(`mods-reference.md:1090-1108`; `crates/horizon-mods/src/runtime.rs:335-343,4899-4932`).
`inventory-tick` reports every claimed stack held or worn each server
tick (512 per call, round-robin) and `players.online` gives every
online player's feet position and dimension per call
(`mods-reference.md:1154, 771-805`). So a server mod **can** keep a
display-entity orbit glued to a player carrying a rune weapon by
re-sending positions each tick — the `cells` example does exactly this
for blocks: four nether-star `show_item` displays are shown once, then
only `move_`d every `REFRESH = 10` ticks so "the client walks them
round without a flicker"
(`crates/horizon-mod-sdk/examples/cells/src/lib.rs:262-330,855-885`,
headless test `tests/item-displays.toml`). That covers third-person /
other-players' view, not the carrier's own hand.

Whether the client's item-model resolver can select on the mod's
per-stack bytes is **not confirmed in the snapshot**: the resolver
reads vanilla components (`minecraft:custom_model_data`,
`has_component`, `component` predicates;
`crates/horizon-assets/src/item_model.rs:1303-1346`), but no read
showed the `set-data` bytes surfacing as one of those components.
Glowing blades via the vanilla enchantment glint are plausible (the
fork honours `textures/misc/enchanted_glint_*` and lists the
`enchantment_glint_override` component), but the mod-bytes-to-glint
bridge is likewise unverified.

Fallback: pre-baked item-model variants driven by vanilla components
(question 5).

### 3. What is the state of the shader API (0.2, WGSL packs), and is it usable by a mod? — Partly (exists for players; not usable by a mod)

Fork snapshot (API 0.1, experimental): the 2026-10-24 removal is
confirmed ("the earlier shader pack code was removed on 2026-10-24",
`docs/api/shaders.md:1-12`), the rewrite has three stages only —
`sky`, `material` (terrain surfaces, not entities, block entities or
particles), `post` — with `shared` WGSL, `override`-constant options,
hot reload and a GPU-time overlay; option values other than defaults,
the overlay, and lighting/shadow stages are under "Not yet"
(`docs/api/shaders.md`, `docs/api/shaders-reference.md`,
`docs/shaders.md`, `crates/horizon-shader-api/`).

Official docs (fetched 2026-11-28) have moved on: the APIs page says
**shader API 0.2**, "Packs for 0.1 no longer load"; the FAQ says both
Horizon `.hshader` packs and Iris/OptiFine packs load from
`shaderpacks/` and are picked in Options > Horizon Settings > Shader
Packs. The reference page itself still fails to load from GitHub.

Usable by `rpg_fx`? **No.** Shader packs are a separate, player-side
concern: registry `shader` kind, installed into `shaderpacks/`, one at
a time, off by default (`docs/shaders.md:16-17,47-55`). No finding
shows a mod shipping, depending on, configuring or enabling a pack, or
a shader stage for held items/entities. Per-rune weapon effects cannot
be delivered through shaders; keep shaders out of the mod's scope.

### 4. Performance costs, limits, and player configuration — Partly

Limits (all fork snapshot, `mods-reference.md` + `docs/mods.md:155-200`):

- HUD shapes: 1024 per mod, kept server-free until replaced (no
  per-frame call needed).
- `effects`: at most 128 per hook call; one particle up to 500
  sprites, scatter 0–64, speed 0–10; heard within 32 blocks (sound 16
  blocks per volume unit); `always-show` draws within 512 blocks
  regardless of the player's particle setting — so by default the
  player's Particles setting is honoured.
- `displays`: 1024 per mod, at most 16 riding one mob; `move_`
  interpolates client-side (client takes at most 59 ticks), which is
  what makes orbits cheap.
- `item-hooks`: 4 KiB per stack, 32 `set-data` writes per call;
  `inventory-tick` turns of at most 512 stacks.
- Sandbox fuel per call: 50M tick / 10M frame instructions; design
  targets 1 ms per tick, 0.1 ms per frame (measured: empty hook
  ~85 ns, coords-hud tick 2.3 µs). A runaway mod is stopped alone.

Configuration: a server mod declares file settings (`config/<mod
id>.toml`, live-reloaded, `config` capability, server-side only) and a
code mod gets an Options > Mods settings page via `ui.set-settings`
plus player-rebindable keys; native mitigations are the vanilla
Particles slider, Distortion Effects (scales `shake`), F1 (hides HUD
shapes), and one-shader-pack-at-a-time. **What the engine does not
provide is a per-effect on/off or density switch**: `rpg_fx` must build
its own (a `config` flag for the server-driven layers plus a settings
page/key for the client layer, e.g. Full / Reduced / Off).

### 5. Can a content-mod item model definition use variants chosen by item data? — Yes (cheap fallback confirmed)

Yes. The fork loads the **full vanilla 26.3 item-definition format**
for content: `assets/<ns>/items/*.json` with node types `model`,
`composite`, `condition`, `select`, `range_dispatch`, `special`,
`bundle/selected_item`, selectable on `custom_model_data` (indexed),
`has_component`, `component` predicates, `damage`, `cooldown`,
`selected`, `carried`, `display_context` and more
(`crates/horizon-assets/src/item_model.rs:1-8,353-560,616-830`;
coverage proof `test_item_model_parity` in
`docs/resource-packs.md:40`). Content mods carry these files unchanged
("Everything else uses vanilla 26.3's own formats",
official Content-mods page; fork `docs/mods.md:393-485`), and the
minimal `ruby-content` example shows the shape
(`crates/horizon-mod-sdk/examples/ruby-content/assets/ruby/items/ruby.json`).
Unknown keys in a block/item declaration are refused, so typos fail
loud at load. One `select` tree keyed on `custom_model_data` (or on a
vanilla component) can serve a whole rune set from a single item id;
see the sketch `docs/spikes/04-client-fx/rune_blade.json` (hand-written,
**not built or checked** — no toolchain available — format per the
loader above). Open point, shared with the per-item-data question: who
writes the driving component value onto a modded stack at 0.2 is the
piece to re-verify once the book/rustdoc is reachable.

### 6. Ranked: cheapest to richest

1. **Item-model variants** (content only) — bake-time cost, ~zero
   runtime; static per-variant look (shape, texture, tint, glint).
2. **Server-driven vanilla particles** (`effects`) — per-spawn packet
   cost, seen by vanilla clients too, honours player particle settings;
   no new shapes, no trails.
3. **Display entities** (`displays`) — interpolated orbits/auras/cores
   from real models (the `cells` orbit pattern), any client sees them;
   costs a server tick update plus entity bandwidth; 1024 cap; cannot
   ride players or hands.
4. **Client HUD drawing** (`render`) — per-client screen-space only;
   wrong layer for world effects, right layer for extra icons/frames.
5. **Shaders** — richest pixels, but global, player-opt-in, cannot be
   shipped or driven per item by a mod, and the API just broke
   (0.1 → 0.2). Out of scope.

Recommendation: ship 1 + 2 for every rune combination, add 3 for
signature effects, keep 4 for UI-adjacent extras, exclude 5.

## Missing from the Horizon mod API (proposed upstream titles)

- `mod API: world-space drawing for client mods (lines, boxes, billboards, particles)`
- `mod API: attach display effects to players and held items, not only to own mobs`
- `mod API: mod-writable per-stack data readable by item-model predicates (custom_model_data path)`
- `mod API: per-mod client effect toggles / effect budget hooks`
- `mod API: per-item shader or glint hooks for code mods (or an explicit non-goal)`

## Examples next to this document

- `docs/spikes/04-client-fx/rune_blade.json` — content item-model
  sketch: one `select` on `minecraft:custom_model_data` mapping rune
  indices to blade models, with fallback. Untested sketch (see Q5).
- `docs/spikes/04-client-fx/rune_blade.declaration.json` — the
  matching content-mod item declaration sketch (`template` +
  `rarity`), per the official Content-mods page. Untested sketch.
- Cited working examples in the fork (not copied): the `cells`
  orbiting-star pattern
  (`crates/horizon-mod-sdk/examples/cells/src/lib.rs:855-885`, tests
  `examples/cells/tests/item-displays.toml`, `effects.toml`) and the
  `ruby-content` minimal content mod.

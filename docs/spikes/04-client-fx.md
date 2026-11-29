# Spike 04: Client rendering and 3D effects

Date: 2026-11-29. Question: what can `rpg_fx` use for a different visual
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
- A local read-only clone of the fork snapshot `b98aa12`
  (2026-10-29). Its mod API is the WIT package
  `horizon:mods@0.1.0` (`crates/horizon-mod-sdk/wit/horizon.wit`,
  generated reference `docs/api/mods-reference.md`, guides
  `docs/api/mods.md`, `docs/mods.md`, `docs/api/shaders.md`,
  `docs/api/shaders-reference.md`, `docs/shaders.md`,
  `docs/resource-packs.md`, example mods
  `crates/horizon-mod-sdk/examples/`, example content mod
  `crates/horizon-mod-sdk/examples/ruby-content`). **A fork-only
  finding is at best "Likely": present in the snapshot, read, not
  run, and not confirmed against the official 0.2 API.** All fork
  evidence below is from reading files, not from running code.

The two sketches beside this document (`04-client-fx/`) are unchecked
against `cargo horizon-mod check` and against the official 0.2 API;
see `04-client-fx/README.md`.

## Verdicts

| Q | Question | Verdict |
|---|---|---|
| 1 | Client drawing API: held-item hooks, world-space drawing, custom particles, trails? | Partly |
| 2 | Effects attached to an item model and driven by per-item data? | Partly |
| 3 | Shader API state (0.2, WGSL packs), usable by a mod? | Partly |
| 4 | Performance costs, limits, player configuration? | Partly |
| 5 | Content-mod item model variants chosen by item data? | Partly |
| 6 | Ranked options, cheapest to richest? | Partly |

### 1. Partly — What client drawing API exists?

Official docs: the Mod-code page lists "Draw, play sounds, read keys"
under "Client, rendering and sound"; the full hook list is in the
unreachable book/rustdoc, so the official 0.2 client-rendering surface
is otherwise silent here.

Fork: a client mod draws **2D HUD shapes only**. The `render`
capability (`experimental = ["render"]`, drawn by the game's own
renderer, "a mod never supplies shader code") offers: `set-hud` (up to
1024 fills/quads/sprites/item-icons/text, drawn over the hotbar, under
chat and screens, hidden with F1), `set-corner`/`clear-corner`,
`gui-size`, `text-width`, `frame-stats`, `shake` (camera only, scaled
by the player's Distortion Effects option), `set-zoom`, `set-minimap`,
`set-far-terrain` (`docs/api/mods-reference.md:459-593`,
`crates/horizon-mod-sdk/wit/horizon.wit:278-360`). Shapes persist
client-side until the mod replaces them, so no per-frame call is
needed. There is **no world-space drawing for client mods** in the
snapshot: no lines, boxes, billboards, particles, trails, or held-item
hooks. `render (world)` — "world-space lines, boxes and billboards,
beside the HUD shapes `render` has" — is listed under **Planned
interfaces** (`docs/mods.md:110-127`). `input.held()` reports only the
main hand's item id, count and hotbar slot (`wit:255`), and
`claim-items` only reroutes the use button (`wit:212-277`).

The first-person hand renderer has no mod hook. Command run against a
local read-only clone of the fork snapshot `b98aa12`:

```
grep -n 'horizon_mods\|horizon-mods\|mod_api\|mods::\|capabilit' \
  crates/horizon-client/src/game/hand.rs \
  crates/horizon-client/src/game/item_draw.rs
```

Result: no matches (exit 1). (`item_draw.rs` contains an internal
`Host` struct implementing the renderer-internal `SpecialHost` trait;
that is the game's own item rendering plumbing, not a mod API.)

World-space visuals in the snapshot are **server-mod-only**
(`api = "0.3"`, experimental): `displays` (block/item/text display
entities, `show`/`show-item`/`move`/`hide`/`ride`) and `effects`
(particles + sounds as server packets) (`mods-reference.md:1051-1090,
1567-1600`; `docs/mods.md:800-855, 961-996`). Items, trails and
vibrations are explicitly **not sent** by `spawn-particle`.

Fallback: screen-space HUD shapes for icon-like extras; real in-world
effects must come from the server side (questions 2, 6).

### 2. Partly — Can effects be attached to an item model and driven by per-item data?

Official docs: the Mod-code page lists Attachments for "a player, an
entity, a block entity, a chunk or a level". Item stacks are not on
the list. Otherwise silent; the book is unreachable.

Fork: there is **no API that attaches anything to a held-item
model**. `displays.ride` carries a display only on one of the mod's
own mobs, never on a player or an item (`mods-reference.md:1088`:
"ride the mod's mob `entity`"; anything else is an error).

Per-item data exists **server-side only**: `item-hooks.set-data`
stores up to 4 KiB of the mod's own bytes on one claimed stack, "saved
with the stack, in its components", only during server hooks, and a
stack carrying data must keep count 1 (`mods-reference.md:1090-1108`;
`crates/horizon-mods/src/runtime.rs:335-343,4899-4932`). The bytes
land in a component keyed `horizon:<mod_id>` (`fn mod_data_key`,
`crates/horizon-client/src/game/server_mods.rs:379-399`), **not** in
`minecraft:custom_model_data` or any component the item-model resolver
selects on — and no read found an API that writes those driving
values. `inventory-tick` reports every claimed stack held or worn each
server tick (512 per call, round-robin) and `players.online` gives
every online player's feet position and dimension per call
(`mods-reference.md:1154, 771-805`).

Whether a display orbit can be kept glued to a *moving player* is
**Could not verify**: the `cells` example only moves four nether-star
`show_item` displays around fixed block positions, re-`move`d every
`REFRESH = 10` ticks so "the client walks them round without a
flicker" (`crates/horizon-mod-sdk/examples/cells/src/lib.rs:262-330,
855-885`, headless test `examples/cells/tests/item-displays.toml`,
present in the fork snapshot, read, not run). Extending that pattern
from a fixed block to a moving player's per-tick position is an
inference, untested. It would in any case cover only the
third-person / other-players' view, never the carrier's own hand.

Glowing blades via the vanilla enchantment glint are plausible (the
fork honours `textures/misc/enchanted_glint_*` and lists the
`enchantment_glint_override` component), but the mod-bytes-to-glint
bridge is likewise unverified.

Fallback: pre-baked item-model variants driven by vanilla components
(question 5).

### 3. Partly — What is the state of the shader API, and is it usable by a mod?

Official docs: the APIs page says **shader API 0.2** ("Packs for 0.1
no longer load"); the FAQ says both Horizon `.hshader` packs and
Iris/OptiFine packs load from `shaderpacks/` and are picked in Options
> Horizon Settings > Shader Packs; the Shader API reference page body
itself still fails to load from GitHub.

Fork: API 0.1, experimental. The 2026-10-24 removal is stated in
the fork's `docs/api/shaders.md:1-12` ("the earlier shader pack code
was removed on 2026-10-24"); the rewrite has three stages only —
`sky`, `material` (terrain surfaces, not entities, block entities or
particles), `post` — with `shared` WGSL, `override`-constant options,
hot reload and a GPU-time overlay; option values other than defaults,
the overlay, and lighting/shadow stages are under "Not yet"
(`docs/api/shaders.md`, `docs/api/shaders-reference.md`,
`docs/shaders.md`, `crates/horizon-shader-api/`).

Usable by `rpg_fx`? **No.** Shader packs are a separate, player-side
concern: registry `shader` kind, installed into `shaderpacks/`, one
at a time, off by default (`docs/shaders.md:16-17,47-55`). No finding
shows a mod shipping, depending on, configuring or enabling a pack, or
a shader stage for held items or entities. Per-rune weapon effects
cannot be delivered through shaders; keep shaders out of the mod's
scope.

### 4. Partly — What are the performance costs and limits, and how can effects be configured?

Official docs: silent on per-mod effect budgets (the Performance page
covers engine-level costs only). The Settings page documents the
Shader packs tab; the Content-mods page documents that multiplayer
refuses mismatched content mods. The 0.2 limits below are therefore
fork-snapshot only.

Fork: engine caps (`docs/api/mods-reference.md`, limits rows cited
below; `docs/mods.md:155-200`, read, not run):

- HUD shapes: 1024 per mod, kept until replaced.
- `effects`: at most 128 per hook call; one particle up to 500
  sprites, scatter 0–64, speed 0–10. Particles reach players within
  32 blocks; sounds carry 16 blocks per volume unit (at least 16).
  `always-show` draws within 512 blocks whatever the player's
  particle setting says — so by default the player's Particles
  setting is honoured.
- `displays`: 1024 per mod, at most 16 riding one mob; `move_`
  interpolates client-side (the client takes at most 59 ticks), which
  is what makes orbits cheap.
- `item-hooks`: 4 KiB per stack, 32 `set-data` writes per call;
  `inventory-tick` turns of at most 512 stacks.
- Sandbox fuel per call: 50M tick / 10M frame instructions; design
  targets 1 ms per tick, 0.1 ms per frame (measured: empty hook
  ~85 ns, coords-hud tick 2.3 µs). A runaway mod is stopped alone.

Configuration limits (the point that matters for design section 7's
"always visible, but configurable"): a per-player preference **can**
reach the server half — the fork documents a client-to-server channel:
`network.send`: "Client mods: sends the same to the server half of the
mod" (`crates/horizon-mod-sdk/wit/horizon.wit:1389-1413`,
`docs/api/mods-reference.md:1330-1360`), "Network and screens"
(`docs/mods.md:1203`), exercised by
`examples/cells/tests/network.toml`. It is `api = "0.3"`,
experimental, fork-only (not confirmed for official 0.2), and works
only with a Horizon client against a Horizon server (vanilla ends are
skipped, sends to them are an error). But the **effect APIs** are
addressed dimension-wide: **`spawn-particle` takes a dimension, not a
player** (`mods-reference.md:1593`), and displays are sent to every
player in the dimension (`mods-reference.md:1055`). Only
`play-sound-to` addresses one player. So a per-player Off or Reduced
for server-driven particles and orbit displays is **still not possible**
— the cause is the effect APIs, not a missing channel. That leaves
"configurable" as a **global server flag** (the `config` file entry
or a server command) **plus each player's vanilla Particles slider**.
Fallback: ship a server-side Full / Reduced / Off flag that scales
counts and hides displays server-wide, read per-player preferences over
`network` where a Horizon-only setup allows it but apply them by
gating what is sent (e.g. per-player sound cues via `play-sound-to`),
and document the vanilla Particles slider as the per-player escape
hatch.

The crowded-fight budget and its pass/fail item are under "Performance
budget" below.

### 5. Partly — Can a content-mod item model definition use variants chosen by item data?

Official docs: an item file is `template` plus `max_stack_size`
(1–99) and `rarity` (`common`, `uncommon`, `rare`, `epic`); everything
else uses vanilla 26.3's own data-pack and resource-pack formats.
Unknown keys in a block or item declaration are refused and the mod
stays off. So the official 0.2 answer is "Yes for pre-baked variants"
— and silent on who writes a driving value.

Fork: the snapshot loads the full vanilla 26.3 item-definition format
from content (`assets/<ns>/items/*.json`): node types `model`,
`composite`, `condition`, `select`, `range_dispatch`, `special`,
`bundle/selected_item`, selectable on `custom_model_data` (indexed),
`has_component`, `component` predicates, `damage`, `cooldown`,
`selected`, `carried`, `display_context` and more
(`crates/horizon-assets/src/item_model.rs:1-8,353-560,616-830`;
parity harness `test_item_model_parity` listed in
`docs/resource-packs.md:40` — present in the fork snapshot, read, not
run). The minimal `ruby-content` example shows the file shape
(`crates/horizon-mod-sdk/examples/ruby-content/assets/ruby/items/ruby.json`).
Declarations are strict: `ItemFile` carries
`#[serde(deny_unknown_fields)]` with only `template`,
`max_stack_size` and `rarity`
(`crates/horizon-mods/src/content.rs:112-118`; load refusal at
`:63,114`).

The part that matters is **Could not verify**: no read found an API
that writes the driving value onto a modded stack. The resolver's
`select` on `custom_model_data` reads the stack's
`minecraft:custom_model_data` **strings** list
(`crates/horizon-assets/src/item_model.rs:1346`); a content
declaration cannot set that component, and the fork's `set-data`
writes to `horizon:<mod_id>` instead
(`crates/horizon-client/src/game/server_mods.rs:379-399`). So: **Yes
for pre-baked variants** (one `select` tree keyed on
`custom_model_data` or a vanilla component can serve a rune set from a
single item id — see the sketch `04-client-fx/rune_blade.json`,
unchecked against `cargo horizon-mod check` and the official 0.2
API), **but the driving value is unverified**, and pre-baked
per-combination files do not scale to design section 7's "generated
from building blocks" (see "Conflict with design section 7").

### 6. Partly — Rank the effect options from cheapest to richest

Official docs: silent on ranking; the order below follows cost (what
the engine does per frame), cheapest first, with richness noted
separately per rung.

Fork: `docs/mods.md:800-810` (particles/sounds as game packets),
`docs/api/mods-reference.md:1567-1600` (`effects`), `:1051-1090`
(`displays`), `:459-593` (`render` HUD shapes), and the `cells` orbit
pattern (`crates/horizon-mod-sdk/examples/cells/src/lib.rs:855-885`,
tests `examples/cells/tests/item-displays.toml`, `effects.toml`,
present in the fork snapshot, read, not run). Rungs 2–4 are fork
`api = "0.3"` experimental server/client capabilities, not confirmed
for official 0.2; rung 1 is content format shared with official 0.2;
rung 5 is official 0.2 per the APIs page but player-side only.

1. **Item-model variants** (content only) — cheapest. Bake-time cost,
   ~zero runtime. Richness: static per-variant look (shape, texture,
   tint, glint); cannot generate combinations at runtime.
2. **Client HUD drawing** (`render`) — near-free. Shapes persist
   client-side until replaced, no per-frame call. Richness: low —
   screen-space only, the wrong layer for world effects, the right
   layer for UI-adjacent extras (icons, frames). Hidden with F1.
3. **Server-driven vanilla particles** (`effects`) — cheap per spawn.
   Packets, so they reach Horizon and vanilla clients alike; honour
   the player's Particles setting unless `always-show`. Richness:
   medium — coloured bursts and auras, but no new shapes; items,
   trails and vibrations are not sent.
4. **Display entities** (`displays`) — moderate. Interpolated
   orbits/auras/cores from real models (the `cells` orbit pattern).
   Richness: high — real 3D models moving smoothly. Cost is a server
   tick update plus entity bandwidth; 1024 per mod; cannot ride
   players or hands; updates in the example lag up to 10 ticks by
   design.
5. **Shaders** — richest pixels, but global, player-opt-in, not
   shippable or drivable per item by a mod, and the API just broke
   (0.1 → 0.2). Out of scope.

Who sees what: particles and sounds reach vanilla clients too (they
are the game's own packets, `docs/mods.md:800-810`). Vanilla block
displays (scaled `minecraft:` cubes) should likewise reach vanilla
clients — inference: the fork only says displays are vanilla entities
sent to players in the dimension (`mods-reference.md:1055`), and a
vanilla client renders vanilla display entities with vanilla models.
A display showing a **mod** item or model, and any item-model variant
or held-item look, shows only on clients running the same content mod
(fork: "a Horizon client needs the same `.hmod` on",
`docs/mods.md:1356`; official Content-mods page: multiplayer needs
matching content mods).

Recommendation (corrected for the Q5 finding): use option 1 for a
**small fixed set** of signature variants, option 3 for per-combination
colour/element coding, option 4 for a few signature auras — not
"option 1 for every rune combination".

## Conflict with design section 7

`docs/design.md` section 7 ("Rune visual effects (3D)") decides:
glowing blades, orbiting cubes, trails, particles and auras as the
first set; always visible but configurable; generated from combinable
pieces, not hand-made per combination. Against the findings:

- **Trails are not possible.** `spawn-particle` excludes items,
  trails and vibrations (`mods-reference.md:1567-1600`), and
  world-space client drawing (the layer a trail renderer would need)
  is only planned (`docs/mods.md:110-127`).
- **Glowing blades and auras on the held item itself have no attach
  point.** No display can ride a player or a hand (Q2), and the hand
  renderer has no mod hook (Q1, grep above). A blade can glow only as
  a pre-baked model variant (glint/tint), and an "aura" only as
  particles or displays around the carrier's body position.
- **"Generated from building blocks" cannot be met by option 1.**
  Item-model variants are pre-baked per combination and do not scale
  to a combinatorial rune set; the driving value has no confirmed
  writer (Q5).
- **"Always visible, but configurable" is global-flag-plus-vanilla-slider
  only.** A per-player preference can reach the server half over the
  fork's `network` channel (Q4), but the effect APIs stay
  dimension-wide, so no per-player Off/Reduced for particles or
  orbit displays. Displays re-sent on a 10-tick cadence and the
  1024-per-mod cap bound what crowded fights can show (see budget).

Buildable first set: glowing blades → pre-baked model variants
(small fixed set); orbiting cubes → display entities around the
carrier (third-person view only); particles → server-driven vanilla
particles; auras → particles or a display core; trails → not
buildable. The maintainer must decide: cut trails and first-person
orbits, or file the upstream `mod API:` issues below and wait; cap
the supported rune-combination space to what pre-baked variants plus
particle colour-coding can express; and accept that configuration is
a global server flag plus the vanilla Particles slider, since
per-player effect toggles are not possible with dimension-wide effect
APIs (Q4).

## Performance budget (crowded fights)

Caps translated into a budget (fork-snapshot caps, read, not run).
Take N = 8 simultaneously visible rune-weapon carriers (a dungeon
party of 4 plus 4 nearby fighters — the most a small arena shows) and
M = 4 displays per carrier (the `cells` orbit size). Displays are
re-`move`d every 10 ticks (2 updates/second each, following the
`cells` refresh that avoids flicker).

- Displays: X = N × M = **32 displays**, far under the 1024-per-mod
  cap; `move_` calls total 64/second (3.2 per tick), each a cheap
  client-interpolated update (client takes at most 59 ticks per move).
- Particles: each carrier gets at most 40 particles/second (two
  `spawn-particle` calls of 20, well under the 128-effects-per-call
  cap), so Y = **320 particles/second** total, each burst ≤ 500
  sprites inside a ≤ 32-block audience.
- Frame budget: the sandbox targets are 1 ms per server tick and
  0.1 ms per rendered frame per mod. Pass threshold Z: median frame
  time on the reference client drops **no more than 5%** versus the
  no-mod baseline, measured as in `docs/mods.md` (`horizon-ctl bench
  10`, three runs each, median compared). 5% keeps effects inside
  run-to-run noise (the fork's own coords-hud comparison shows
  medians differing by less than the spread) while catching a real
  regression.

Exceeding the budget falls back to: fewer orbiters per carrier
(M = 2), slower refresh (every 20 ticks), particle counts halved by
the global Reduced flag (Q4) — never to `always-show` spam.

## Test plan (run in game once the tool works)

Setup for steps 1–2 and 5–7: one Horizon server with the test
server mod installed, and Horizon clients holding the test rune
weapon. Steps needing 8 carriers (step 7) use 8 signed-in Horizon
clients on one LAN server (or harness-driven bots, one per carrier,
each holding the weapon); every client runs the same content mod, as
multiplayer requires.

1. set-data switches the held variant. Server mod claims a content
   item and writes `set-data` on the carrier's held slot; take a
   screenshot of the carrier's client one second after the change
   and read the server log line for the write. Expected: the held
   model switches variant. Pass: the screenshot shows the new
   variant and the log confirms the write; fail: old variant still
   shown.
2. set-data bytes reach the item-model resolver. Repeat step 1 with
   a `select` tree keyed on the `horizon:<mod_id>` component and on
   `minecraft:custom_model_data`; after each write, screenshot the
   held item and dump the stack's components from the server log.
   Expected: unknown. Pass: the outcome is recorded with evidence
   (screenshot plus component dump showing which key, if any, the
   resolver read); fail: inconclusive.
3. A display orbit follows a moving player. Carrier walks a straight
   20 s path while the server re-`move`s 4 displays every 10 ticks
   from `players.online` positions; record carrier and display
   positions from the server log. Expected: the orbit stays centred
   on the carrier. Pass: position error under **0.5 blocks** over
   the 20 s (half a block keeps the orbit visibly attached at
   third-person distance); fail: error at or above 0.5 blocks, or
   visible flicker from despawn/respawn.
4. Particle caps at Particles = Minimal. Spawn 500-count dust with
   and without `always-show`. Expected: the player's setting is
   honoured by default. Pass: `always-show = false` renders strictly
   fewer sprites than `always-show = true` under Minimal; fail:
   counts equal, or the game ignores the setting.
5. Crowded-fight budget. 8 carriers × 4 displays moved every 10 ticks
   + 320 particles/second (see budget). Pass: median frame time drop
   ≤ 5% versus baseline, no display flicker, no fuel-limit trips in
   the log; fail: any of the three.

## Official-docs checks to repeat when the book is reachable

- Who writes `custom_model_data` at official 0.2 (book/rustdoc
  lookup). Done when: a named API, or a filed `mod API:` issue.
- effects, displays, config and network exist unchanged at 0.2
  (reference comparison against the fork names). Done when: same
  names and semantics, or a recorded diff.

## Missing from the Horizon mod API (proposed upstream titles)

- `mod API: world-space drawing for client mods (lines, boxes, billboards, particles)`
- `mod API: attach display effects to players and held items, not only to own mobs`
- `mod API: mod-writable per-stack data readable by item-model predicates (custom_model_data path)`
- `mod API: per-mod client effect toggles / effect budget hooks`
- `mod API: per-item shader or glint hooks for code mods (or an explicit non-goal)`

## Examples next to this document

- `04-client-fx/rune_blade.json` — content item-model sketch: one
  `select` on `minecraft:custom_model_data` (which the resolver reads
  as a **strings** list; the float-driven form is `range_dispatch`
  with thresholds) mapping rune indices to blade models, with
  fallback. Unchecked against `cargo horizon-mod check` and the
  official 0.2 API; see `04-client-fx/README.md`.
- `04-client-fx/rune_blade.declaration.json` — the matching
  content-mod item declaration sketch (`template`, `max_stack_size`,
  `rarity` only, per the official Content-mods page). Unchecked;
  see `04-client-fx/README.md`.
- Cited examples in the fork (present in the fork snapshot, read, not
  run, not copied): the `cells` orbiting-star pattern
  (`crates/horizon-mod-sdk/examples/cells/src/lib.rs:855-885`, tests
  `examples/cells/tests/item-displays.toml`, `effects.toml`) and the
  `ruby-content` minimal content mod.

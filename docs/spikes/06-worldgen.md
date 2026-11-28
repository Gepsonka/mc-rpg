# Spike 06: World generation — structures, roads, regions, dimensions

Date: 2026-11-29. Machine: Windows 11, Git Bash. Rust 1.100.1 present.
No game run, no mod built: `github.com/horizon-rust/horizon` still returns
404, so `cargo-horizon-mod` cannot be installed and the
`horizon-mod-api` rustdoc / modding book are unreachable (same blocker
as spike 01). Nothing was executed from any third-party source.

Provenance labels used below:

- **Official docs** — `https://playhorizon.dev/docs/*` fetched 2026-11-29
  (current API `api = "0.2"`, code mods implement `mod_api::Hooks`).
  Only the pages whose text survived the site's JS shell are cited.
- **Fork snapshot** — `Qwerner88880/horizon-game` at commit `b98aa12`
  (2026-10-29), read-only grep/sed inspection, never built or run.
  Its mod API is the WIT package `horizon:mods@0.1.0`
  (`crates/horizon-mod-sdk/wit/horizon.wit`, generated reference
  `docs/api/mods-reference.md`, guides `docs/mods.md`,
  `docs/native-mods.md`, `docs/modpacks.md`, examples
  `crates/horizon-mod-sdk/examples/*`). The current official API is
  `api = "0.2"` with `mod_api::Hooks` — **the two differ a lot**, so a
  fork-only finding is at best "Likely": present in the fork snapshot,
  not confirmed against the official 0.2 API.

Small non-built examples live next to this document in
`docs/spikes/06-worldgen/`: a jigsaw structure, its structure set, one
template pool, one biome tag, and `region_strength.rs` (pure strength
function with unit tests, verified with `rustc --test`: 6 passed).
The JSON files are vanilla-26.3-shaped illustrations — they were **not**
validated by `cargo horizon-mod check` (tool uninstallable, see above).

## Verdicts

### 1. Content-mod structures, template pools and structure sets in practice — Yes

How verified:

- Official docs (`/docs/content-mods`, fetched 2026-11-29): "A content
  mod can also carry structures, template pools and structure sets in
  its namespace, and add its own pieces to vanilla's villages or to
  another mod's pools."
- Fork `docs/mods.md:452-466`: a mod appends to sets/pools it does not
  own with a file in its own namespace holding `horizon:add_to`
  ("What lithostitched's `add_structure_set_entries` and
  `add_template_pool_elements` modifiers do"), e.g.
  `{ "horizon:add_to": "minecraft:villages", "structures": [...] }`.
  Tags merge like data-pack tags; `minecraft` files are tags only.
- Fork engine implements the vanilla 26.3 machinery the JSON feeds:
  `crates/horizon-world/src/worldgen/structure/jigsaw.rs` (jigsaw
  `assemble`, `Pool`, `PoolPiece`, `processors/`), `structure/start.rs`
  (`Placement::RandomSpread { spacing, separation, salt }` decoded at
  `start.rs:402-430`, plus carried-mod extras
  `horizon:min_distance_from_world_origin` and `horizon:exclusion_zone`
  at `start.rs:445-467`), biome allow-lists per structure decoded from
  tags (`start.rs:221-240`) and filtered per chunk
  (`generator_structures.rs:196-202`), `horizon:enhanced_terrain_adaptation`
  kernel on structures/pool elements (`docs/mods.md:468-483`).
- Fork `docs/modpacks.md:251-254`: carried mods' "structures, structure
  sets, template pools, processor lists, configured and placed features
  join the `worldgen/*.json` bundles", templates under
  `worldgen/structure/<ns>/`, biome tags merged into
  `worldgen/biome_tags.json`.
- Spacing/separation work as vanilla's: `random_spread` with spacing,
  separation and salt; carried-library spreads (`advanced_random_spread`,
  generic jigsaws) are mapped onto vanilla types
  (`docs/modpacks.md:447-456`). One structure starts per chunk per set
  (`generator_structures.rs:322-326`).

Fallback: none needed for the mechanism. Exact per-field schema
acceptance is not end-to-end verified (no checked build possible);
keep structures vanilla-shaped — see `06-worldgen/*.json`.

### 2. Procedural dungeon layouts via template pools — Yes

How verified: fork `structure/jigsaw.rs:959-982` (`assemble`,
`assemble_drawing`), `Pool`/`Pools`/`PoolPiece` (`jigsaw.rs:393-560`)
with single/legacy/list elements and processor lists (`structure/processor/`);
carried jigsaw dungeons from YUNG/Moog/Repurposed Structures are mapped
to `minecraft:jigsaw` and start in-game (`docs/modpacks.md:447-470`,
e.g. Moog's spacing multiplier and `horizon:start_checks` terrain/liquid
rules). Procedural assembly is vanilla jigsaw semantics driven by data,
no code needed.

Fallback: single-element pools (handcrafted rooms) if pool assembly
ever surprises; handcrafted + procedural mix is already the design
(`docs/design.md` §8).

### 3. Sky and Nether placement, marked boss lairs — Partly

- Sky placement — **Likely yes.** Fork `height_provider.rs:13-35`
  decodes `constant`/`uniform`/`biased_to_bottom`/`very_biased_to_bottom`/
  `trapezoid` start heights over vertical anchors (absolute, above
  bottom, below top — `docs/vertical-anchors.md`), and End-city
  generation exists (`structure/end_city.rs`). The example
  `structure_example.json` uses `{ "absolute": 180 }`.
- Nether placement — **Likely yes.** Nether-fortress generation exists
  (`structure/fortress.rs`); per-dimension generators carry their own
  build ranges (`generator.rs:703-712`); structures select Nether biomes
  through biome tags like everything else. Fork
  `docs/modpacks.md:321` rates "Nether Structures" as carried (Partly —
  that rating is about a ported Java mod pack, not a guarantee).
- Boss lairs **marked** (queryable at runtime) — **No.** The fork
  server API exposes only `get-block`/`get-biome` reads
  (`horizon.wit:679-685`, `docs/api/mods-reference.md:809-824`): no
  structure-locate query, no world-seed/spawn accessor, no
  structure-placement call. Whether the official 0.2 `Hooks` API has
  one **could not be verified** (`cargo horizon-mod hooks` unrunnable,
  rustdoc unreachable).

Fallback: keys are items plus interaction hooks (unaffected); lair
identity comes from fixed coordinates the mod records itself
(e.g. in world-travelled storage) rather than from a locate query;
surface signposts mark entrances (sign *text* itself is unverified,
see Q4).

### 4. Roads with signposts between settlements — No at worldgen; Partly via runtime fallback

How verified:

- No inter-structure connector exists in the fork: each structure set
  starts independently per chunk (`generator_structures.rs:322-326`);
  grep over `crates/horizon-world/src/worldgen/structure/` finds no
  road/path/linking logic. The fork server API has no worldgen or
  chunk-generation hook at all — `world` is post-generation read/patch
  only (`horizon.wit:668-691`, "Not there yet" list in
  `docs/api/mods.md:86-107` lists worldgen-adjacent work as future).
  The feasibility fallback ("road pieces placed by a hook") therefore
  cannot mean a worldgen hook.
- Streets *inside* one settlement — **Likely yes**: vanilla villages
  build streets as jigsaw pool pieces, and pools/elements/processors
  are all carried (Q1/Q2 evidence).

Fallback (the viable design): a server-side tick hook paves roads at
runtime with block changes (`set-blocks`, ≤4096 per call, applied
before the next tick, `/setblock` semantics — neighbours, light, block
entities, all players told; changes in unloaded chunks are skipped:
`horizon.wit:686-691`, `docs/mods.md` server-mods table). Consequences:
roads only extend through loaded chunks, and long roads cost many
ticks of budget — pave lazily around players, in short segments.
Signposts: placeable as blocks, but custom sign *text* has no verified
path (`set-blocks` carries state strings only, no NBT/text argument in
the API seen) — fallback is distinctive marker blocks/patterns plus
chat or broadcast directions. Proposed upstream issue below.

### 5. Custom biomes / code-driven generation — No

How verified:

- Fork `docs/modpacks.md:251-254`: "Mod biomes, noise and density
  functions are not carried yet." Biome tags referencing biomes Horizon
  does not have are dropped from the merge.
- No worldgen participation for code mods in the fork server API
  (Q4 evidence); the only generation-adjacent knobs are static data
  (sets/pools/tags). Whether official 0.2 `Hooks`/`Parts` add one
  could not be verified (rustdoc unreachable).

Fallback (no redesign needed): place structures with vanilla biome
tags (`06-worldgen/biome_tag_example.json`); compute region identity
at runtime from position + `get-biome` reads instead of custom biomes.

### 6. Region and strength from distance to spawn, read cheaply — Partly

- The strength mapping itself — **Yes, trivially cheap.** Pure float
  maths; verified by `rustc --test` on
  `06-worldgen/region_strength.rs` (6 tests pass: origin band, band
  edges, axis choice, offset origin, cap at 5). Per-position cost is a
  few float ops; per-tick polling of online players is negligible.
- Position/biome reads — **Yes, cheap.** `get-block`/`get-biome` are
  loaded-chunk map lookups, no world copy
  (`docs/mods.md` server-mods section: "the game lends a server mod's
  call the levels' chunk maps (moved, not copied...) so a read costs a
  map lookup"). Unloaded positions read as none — handle as unknown.
- Distance **from spawn** — **Could not verify / missing.** No
  world-spawn, seed, or level-data accessor exists in the fork server
  API (`players.online` gives live player positions only:
  `horizon.wit:636-664`). Official 0.2 Hooks unverifiable here.

Fallback: the mod records its own origin in world-travelled storage
(world origin, first observed player position, or an admin-registered
point) and measures from that; `get-biome` supplements identity.
Proposed upstream issue below.

### 7. Corruption (block and biome change over time) via hooks, and cost — Partly

- Block corruption — **Yes, with a per-tick budget.** `set-blocks`
  (≤4096 blocks per call, all states validated up front — one bad
  state queues nothing) applies after the call, before that dimension's
  next tick, with full `/setblock` side effects
  (`horizon.wit:686-691`, `docs/api/mods-reference.md:809-824`, fork
  `docs/mods.md` capability `world` rows). There is no random-tick or
  scheduled-block hook and no way to force chunks loaded, so spread
  only advances in loaded chunks and must be paced (e.g. a few hundred
  cells per tick) to stay inside the 20-ticks/s simulation.
- Biome corruption — **No.** `get-biome` is read-only; no `set-biome`
  or equivalent exists in the API seen.

Fallback: corrupt at block level (spread tracked in world-travelled
storage), keep a per-chunk corruption tag the other mods read instead
of a true biome rewrite, and sell the visuals with block changes plus
particles/sounds (fork `effects` capability:
`docs/mods.md` "Particles and sounds" — dimension-local, players
within range; single-player window included as a guest of its server).
Proposed upstream issues below.

## Anything missing from the Horizon mod API

Suggested upstream issue titles (repo `horizon-rust/horizon`,
unreachable at spike time — maintainer files them):

- `mod API: query world spawn, seed and structure positions at runtime` (Q3, Q6 — locate support / spawn accessor)
- `mod API: set biome at a position at runtime` (Q7 — true biome corruption)
- `mod API: sign text and block-entity data through block changes` (Q4 — signposts)
- `mod API: take part in chunk generation (structures, roads)` (Q4, Q5 — or an explicit "not planned" so the runtime-paving fallback is confirmed as *the* design)
- `mod API: query chunk load state` (Q4, Q7 — pacing roads/corruption without probing blind)

## Design consequences for `rpg_regions`, `rpg_settlements`, `rpg_dungeons`

1. Settlements, towns, castles, underground/sky/hell dungeons and
   procedural jigsaw dungeons all fit in **content mods** (data only).
   No code is needed to generate them.
2. **Roads between settlements are runtime-built, not worldgen.**
   `rpg_settlements` paves lazily around players; inter-mod contract
   stays data-first (road endpoints as data, never cross-mod calls).
3. `rpg_regions` needs **no custom biomes**: strength is a pure
   function of (own-origin-relative) position, corruption is block-level
   plus stored tags. Both degrade gracefully when played alone.
4. Corruption and roads only advance in **loaded chunks** — the recurring
   pacing constraint for both mods.

# Spike 06: World generation — structures, roads, regions, dimensions

Date: 2026-11-29. Unbuilt, unchecked: `github.com/horizon-rust/horizon`
returns 404, so the SDK, `cargo horizon-mod`, the `horizon-mod-api`
rustdoc and the modding book were unreachable, and the JSON sketches
were not validated by any checker.

Provenance labels used below:

- **Official docs** — `https://playhorizon.dev/docs/*` fetched
  2026-11-29 (current API `api = "0.2"`, code mods implement
  `mod_api::Hooks`). Only the pages whose text survived the site's JS
  shell are cited; otherwise the page is "silent" and the book
  "unreachable".
- **Fork snapshot** — `Qwerner88880/horizon-game` at commit `b98aa12`
  (2026-10-29), read, not run. Its mod API is the WIT package
  `horizon:mods@0.1.0` (`crates/horizon-mod-sdk/wit/horizon.wit`,
  generated reference `docs/api/mods-reference.md`, guides
  `docs/mods.md`, `docs/modpacks.md`, examples
  `crates/horizon-mod-sdk/examples/*`). The current official API is
  `api = "0.2"` with `mod_api::Hooks` — the two differ a lot, so a
  fork-only finding is at best "Likely": present in the fork snapshot,
  not confirmed against the official 0.2 API.

Small non-built examples live next to this document in
`docs/spikes/06-worldgen/`: a jigsaw structure, its structure set, one
template pool, one biome tag, and `region_strength.rs` (pure strength
function with unit tests: 6 passed under `rustc --test`).

## Summary

| # | Question | Verdict |
|---|---|---|
| 1 | Content-mod structures, template pools, structure sets | Yes |
| 2 | Procedural dungeon layouts via template pools | Yes |
| 3 | Sky and Nether placement, marked boss lairs | Partly |
| 4 | Roads with signposts connecting settlements | Partly |
| 5 | Custom biomes, code-driven generation | Could not verify |
| 6 | Region strength from distance to spawn, read cheaply | Partly |
| 7 | Corruption via hooks, and cost | Partly |

## Verdicts

### 1. Yes — content-mod structures, template pools and structure sets in practice

Official docs: the `/docs/content-mods` page states a content mod "can
also carry structures, template pools and structure sets in its
namespace, and add its own pieces to vanilla's villages or to another
mod's pools"; the book's content-mods page holds the details (book
unreachable).

Fork: `docs/mods.md:452-466` — a mod appends to sets/pools it does not
own with a file in its own namespace holding `horizon:add_to`
("What lithostitched's `add_structure_set_entries` and
`add_template_pool_elements` modifiers do"), e.g.
`{ "horizon:add_to": "minecraft:villages", "structures": [...] }`;
tags merge like data-pack tags and `minecraft` files are tags only.
`docs/modpacks.md:251-254` — carried mods' "structures, structure
sets, template pools, processor lists, configured and placed features
join the `worldgen/*.json` bundles", templates under
`worldgen/structure/<ns>/`, biome tags merged into
`worldgen/biome_tags.json`.

The fork's code reads the vanilla 26.3 machinery the JSON feeds:
jigsaw `assemble`/`Pool`/`PoolPiece`/`processors/`
(`crates/horizon-world/src/worldgen/structure/jigsaw.rs:393-560,959-982`);
`Placement::RandomSpread { spacing, separation, salt }` plus
carried-mod extras `horizon:min_distance_from_world_origin` and
`horizon:exclusion_zone` (`structure/start.rs:402-467`); the
structure `biomes` allow-list decoded from tags
(`structure/start.rs:385`) and filtered per chunk
(`generator_structures.rs:196-202`); `horizon:enhanced_terrain_adaptation`
(`docs/mods.md:468-483`). One structure starts per chunk per set
(`generator_structures.rs:322-326`).

Fallback: none needed for the mechanism. Exact per-field schema
acceptance is unbuilt, unchecked; keep structures vanilla-shaped —
see `06-worldgen/*.json`.

### 2. Yes — procedural dungeon layouts via template pools

Official docs: the `/docs/content-mods` page names template pools as
content-mod cargo; silent on assembly semantics (book unreachable).

Fork: `structure/jigsaw.rs:959-982` (`assemble`,
`assemble_drawing`), `Pool`/`Pools`/`PoolPiece`
(`jigsaw.rs:393-560`), processor lists (`structure/processor/`).
The fork's docs state carried jigsaw dungeons from YUNG/Moog/
Repurposed Structures are mapped to `minecraft:jigsaw`
(`docs/modpacks.md:447-470`, e.g. Moog's spacing multiplier and
`horizon:start_checks` terrain/liquid rules). Procedural assembly is
vanilla jigsaw semantics driven by data; no code needed. This is read,
not run: no generated dungeon was observed, only code and docs.

Fallback: single-element pools (handcrafted rooms) if pool assembly
ever surprises; handcrafted + procedural mix is already the design
(`docs/design.md` §8).

### 3. Partly — sky and Nether placement, and marked boss lairs

Official docs: silent on altitude, dimensions and locating structures
in the reachable pages (book unreachable).

Fork: sky placement — the fork's code reads `constant`/`uniform`/
`biased_to_bottom`/`very_biased_to_bottom`/`trapezoid` start heights
over vertical anchors (decoder `height_provider.rs:37-100`, kinds
`height_provider.rs:13-35`; anchors in `docs/vertical-anchors.md`),
and End-city generation exists (`structure/end_city.rs`). The sketch
`structure_example.json` uses a fixed absolute start of Y 180 with no
heightmap projection. Nether placement — Nether-fortress generation
exists (`structure/fortress.rs`); per-dimension generators carry their
own build ranges (`generator.rs:703-712`); structures select Nether
biomes through biome tags like everything else. The fork's docs rate
"carried Nether Structures" as Partly (`docs/modpacks.md:321`), a
rating about a ported Java mod pack, not a guarantee. Sky and Nether
placement are fork snapshot only, not confirmed for 0.2.

Boss lairs marked (queryable at runtime) — Could not verify: the fork
server API exposes only `get-block`/`get-biome` reads
(`horizon.wit:679-685`, `docs/api/mods-reference.md:809-824`): no
structure-locate query, no world-seed/spawn accessor, no
structure-placement call — fork snapshot only, not confirmed for 0.2.
Whether the official 0.2 `Hooks` API has one is unknown
(`cargo horizon-mod hooks` unrunnable, rustdoc unreachable).

Fallback: keys are items plus interaction hooks (unaffected); lair
identity comes from fixed coordinates the mod records itself (Q6
fallback) rather than from a locate query; surface signposts mark
entrances (sign *text* itself is unverified, see Q4).

### 4. Partly — roads with signposts connecting settlements

Official docs: silent on roads in the reachable pages (book
unreachable).

Fork: no inter-structure connector exists in the fork's code — each
structure set starts independently per chunk
(`generator_structures.rs:322-326`); grep over
`crates/horizon-world/src/worldgen/structure/` finds no road, path or
linking logic. The fork server API has no worldgen or chunk-generation
hook — `world` is post-generation read/patch only
(`horizon.wit:668-691`). The
old fallback ("road pieces placed by a hook") therefore cannot mean a
worldgen hook. Streets *inside* one settlement are Likely: vanilla
villages build streets as jigsaw pool pieces, and the fork's code
reads pools, elements and processors (Q1/Q2 evidence) — fork snapshot
only, not confirmed for 0.2.

Fallback (the viable design): a server-side tick hook paves roads at
runtime with block changes (`set-blocks`, ≤4096 per call, applied
before the next tick, `/setblock` semantics — neighbours, light, block
entities, every player told; changes for a dimension whose level is
not ticking queue up to 65,536 blocks; a change in an unloaded chunk
is skipped: `horizon.wit:686-691`, `docs/mods.md:545-550` and the
server-mods `world` rows). Note the API gap this rests on: `world` is
`api = "0.3"`, experimental, in the fork, while the project and the
official docs are on 0.2. Consequences: roads only extend through
loaded chunks, and long roads cost many ticks of budget — pave lazily
around players, in short segments. Signposts are placeable as blocks,
but custom sign *text* has no path in the API read (`set-blocks`
carries state strings only, no NBT/text argument) — fallback is
distinctive marker blocks/patterns plus chat or broadcast directions.
Proposed upstream issues below.

### 5. Could not verify — custom biomes or code-driven generation

Official docs: `/docs/make-a-mod` and `/docs/mods` list world
generation as content-mod data while data packs do not apply it yet;
silent on custom biomes and on generation hooks in the reachable
pages (book unreachable).

Fork: `docs/modpacks.md:251-254` states "Mod biomes, noise and density
functions are not carried yet" — but that page is about carrying
*Java* mods into Horizon, not about what the content-mod format or a
code mod may declare, so it does not settle the question. The fork
server API read has no worldgen or chunk-generation hook (Q4
evidence); the only generation-adjacent knobs are static data
(sets/pools/tags). Whether official 0.2 `Hooks`/`Parts` add any is
unknown (rustdoc unreachable) — fork snapshot only, not confirmed
for 0.2.

Fallback (no redesign needed either way): place structures with
vanilla biome tags (`06-worldgen/biome_tag_example.json`); compute
region identity at runtime from position + `get-biome` reads instead
of custom biomes.

### 6. Partly — region and strength from distance to spawn, read cheaply

Official docs: the `/docs/mod-code` page names attachments "on a
player, an entity, a block entity, a chunk or a level" and per-moment
hooks — the likely official building blocks for an origin record and
per-chunk tags — but shows no world-spawn query in the reachable text
(book unreachable).

Fork: the strength mapping itself is pure float maths, read, not run
as game code — `06-worldgen/region_strength.rs` passes 6/6 under
`rustc --test` (origin band, band edges, axis choice, offset origin,
cap). Position/biome reads are loaded-chunk map lookups with no world
copy (`docs/mods.md` server-mods section: "the game lends a server
mod's call the levels' chunk maps (moved, not copied...) so a read
costs a map lookup"; `docs/api/mods-reference.md:809-824`); unloaded
positions read as none — handle as unknown. Distance **from spawn** is
the gap: no world-spawn, seed, or level-data accessor exists in the
fork server API read (`players.online` gives live player positions
only: `horizon.wit:636-664`) — fork snapshot only, not confirmed
for 0.2.

Fallback: the mod records its own origin — world origin, first
observed player position, or an admin-registered point — in the fork's
`saved-data` capability (world-travelled bytes: 64 KiB per key,
256 keys, 1 MiB per mod: `horizon.wit:956-966`) or, on the official
API, the likely equivalent chunk-or-level attachment; a 3-double
origin plus a few per-chunk tags fit either quota thousands of times
over. `get-biome` supplements identity.

### 7. Partly — corruption (block and biome change over time) via hooks, and cost

Official docs: silent on block/biome writes in the reachable pages
(book unreachable).

Fork: block corruption rests on the `world` capability
(`set-blocks`, ≤4096 blocks per call, all states validated up front —
one bad state queues nothing; applied after the call, before that
dimension's next tick, with full `/setblock` side effects;
`horizon.wit:686-691`, `docs/api/mods-reference.md:809-824`, fork
`docs/mods.md` capability `world` rows) — but that capability is
`api = "0.3"`, experimental, in the fork, while the project and the
official docs are on 0.2: fork snapshot only, not confirmed for 0.2.
Cost facts from the fork's docs: each change costs a full `/setblock`
(neighbours, light, block entities, all players told); changes for a
non-ticking dimension queue up to 65,536 blocks
(`docs/mods.md:545-550`); unloaded-chunk changes are skipped. There is
no random-tick or scheduled-block hook and no way to force chunks
loaded in the API read, so spread only advances in loaded chunks and
must be paced to stay inside the 20-ticks/s simulation. Biome
corruption — Could not verify: `get-biome` is read-only and no
`set-biome` or equivalent appears in the API read (fork snapshot
only, not confirmed for 0.2).

Fallback: corrupt at block level (frontier tracked in `saved-data` /
chunk-or-level attachments — quotas in Q6), keep a per-chunk
corruption tag the other mods read instead of a true biome rewrite.
Sizing: one byte per chunk (stage 0–255) for 10,000 tracked chunks is
about 10 KiB, 1% of the 1 MiB `saved-data` budget — but the 256-key
cap means tags must be packed into few keys (one key per region
with a packed chunk map), never one key per chunk.
and sell the visuals with block changes plus particles/sounds (fork
`effects` capability: `docs/mods.md` "Particles and sounds" —
dimension-local, players within range; single-player window included
as a guest of its server). Proposed upstream issues below.

## Test plan (for once the tool and the 0.2 API are reachable)

Each item states the step, the expected result and the pass/fail
threshold. This plan has not been carried out.

1. Structure acceptance: put `06-worldgen/structure_example.json`,
   `structure_set_example.json`, `template_pool_example.json` and
   `biome_tag_example.json` in a scratch content mod (own namespace,
   missing templates listed in `06-worldgen/README.md` added) and run
   `cargo horizon-mod check`. Expected: check passes with no errors.
   Pass = zero errors; fail = any refusal (quote the reason).
2. Jigsaw assembly: pool with the three weighted room elements, new
   world on a fixed seed, walk the dungeon. Expected: at least two
   different room pieces placed. Pass = ≥2 distinct elements present;
   fail = only fallback/air.
3. Sky start: fixed absolute start Y 180, teleport to the structure
   column. Expected: pieces sit at Y ≈ 180, not at surface + 180
   (no heightmap projection in the sketch). Pass = anchor within ±8
   of 180; fail = surface-relative placement.
4. Block-change budget: one `set-blocks` call of 4096 blocks in
   loaded chunks. Expected: all applied before the next tick and the
   tick stays under 50 ms on the reference machine. Pass = applied +
   tick ≤ 50 ms; fail = drops or a slower tick (then halve the batch
   and re-run).
5. Unloaded reads: read a position in a chunk with nothing loaded.
   Expected: none, and the mod treats the region as unknown (no
   strength shown, no writes queued). Pass = unknown-path taken;
   fail = crash, default biome assumed, or blind write.
6. Origin persistence: record an origin, close and reopen the world,
   read it back. Expected: identical coordinates. Pass = exact match;
   fail = any drift or loss.
7. Pacing: corrupt a 10,000-block area and pave a 500-block road with
   the chosen per-tick batches. Expected: both finish with ticks
   ≤ 50 ms throughout. Pass = no tick over budget; fail = any overrun
   (then lower the batch and re-run).

## Decisions for the maintainer

- `docs/design.md` §11 requires settlements "connected by roads with
  road signs". No worldgen road mechanism was found in either source.
  Either accept **runtime-built roads** (paved lazily, loaded chunks
  only — remote roads do not exist until a player goes there) or
  change §11.
- `docs/design.md` §1/§11 require spreading corruption and corrupted
  castles. No biome-rewrite path was found in either source. Either
  accept **block-level corruption plus stored per-chunk tags** instead
  of true biome conversion, or change the design (true biome rewrite
  needs an upstream `mod API:` issue, listed below).
- Who sees what: runtime-placed blocks are ordinary blocks, so every
  client sees them, vanilla clients included. Content-mod blocks and
  items are separate registry entries: a client without the mod is
  refused on join (see `docs/feasibility.md`, multiplayer row), so new
  blocks are never silently invisible — they are either installed or
  rejected. Server-sent particles/sounds reach clients in range
  without a client mod; anything drawn by a client half is seen only
  by players running it.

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
   procedural jigsaw dungeons fit the content-mod data read in both
   sources. No code is needed to generate them.
2. **Roads between settlements are runtime-built, not worldgen**
   (maintainer to confirm, above). `rpg_settlements` paves lazily
   around players; inter-mod contract stays data-first (road
   endpoints as data, never cross-mod calls).
3. `rpg_regions` needs **no custom biomes**: strength is a pure
   function of own-origin-relative position, corruption is block-level
   plus stored tags. Both degrade gracefully when played alone.
4. Corruption and roads only advance in **loaded chunks** — the
   recurring pacing constraint for both mods.

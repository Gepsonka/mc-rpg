# M0 summary: what Horizon allows, and what you need to decide

Written 2026-11-29, after all eight API spikes were merged. This page is the short version of `docs/spikes/01-*.md` to `08-*.md` and `docs/feasibility.md`. Read it before writing the M1 tickets.

## How far to trust this

Nearly everything below comes from a **third-party snapshot** of Horizon (`Qwerner88880/horizon-game`, commit b98aa12, 2026-10-29, mod API `horizon:mods@0.1.0` with some capabilities on `api = "0.3"`), read but never built or run. The official repo `horizon-rust/horizon` and its modding book returned 404 the whole time, and the official docs only describe the current API (`api = "0.2"`, `mod_api::Hooks`) in outline. So:

- Official docs **confirm** only: content mods can carry items (with rarity), blocks, recipes, loot tables, structures, template pools and structure sets; mods can depend on each other with `optional = true`; players need matching mods on both sides; code mods are experimental.
- Everything else is "the fork snapshot shows this", at best **Partly** or **Could not verify** for 0.2. Nothing was tested in the game.
- When the official repo is back, every row marked fork-only needs a re-check (list at the end).

## The eight spikes in one table

| # | Question | Result for the design |
|---|---|---|
| 1 | Tooling and dev loop | Could not build anything: `cargo-horizon-mod`, the SDK and the book live in the 404 repo. Rust and the C++ build tools are now installed on this machine. Recommendation (untested): share tiny enums through data and tags, not through a shared crate. |
| 2 | Per-item data (runes) | Possible in the fork: up to 4 KiB per claimed stack, saved with the item. Only the claiming mod can read its own bytes, so `rpg_runes` must claim every weapon and armour id. Hooks do not give the held slot (a scan is needed). Replacing vanilla enchantments cannot be enforced. Tooltips cannot show runes. |
| 3 | New mobs | **No** new entity types, models, AI goals or attributes in the fork. Fallback: invisible vanilla mob plus display-model props, damage scaling and manual spawning. |
| 4 | 3D rune effects | No trails and no effect attached to the held item. Buildable: item-model variants (pre-baked), HUD shapes, vanilla particles, display entities (need the mod on the client). Effects are dimension-wide, so no per-player Off for particles or displays. |
| 5 | Hotkeys, HUD, screens | Hotkeys with rebinding, HUD text, item icons and bars exist; custom screens have fixed widgets (no text input); a client-to-server channel exists between the halves of one mod. All experimental, Horizon clients only. |
| 6 | World generation | Structures, template pools and procedural jigsaw dungeons: **Yes** (also official). Sky and Nether placement and boss lairs: Partly. Roads with signposts: no mechanism, so runtime-built. Custom biomes: Could not verify. |
| 7 | Combat hooks | Fixed damage works only for melee, main hand, claimed items, within 0 to 4x. Armour runes cannot react to mob melee, arrows or PvP. Kills visible only for player melee. Mob damage is not hooked (so boss damage cannot scale with players). No boss bar. |
| 8 | Cross-mod calls | A server-only message bus exists (untrusted bytes, size and rate caps, no synchronous call). `requires` is a hard gate and breaks the standalone rule. A runtime tag reader for server mods is unverified. Draft contracts are in `docs/contracts.md`. |

## What this means for your wishlist

| Wish | Verdict |
|---|---|
| Towns, castles, villages, procedural dungeons (incl. sky, hell) | **Buildable** (structures confirmed officially; sky/Nether placement fork-only). |
| Weapons with six tiers, runes, rune table | **Buildable, with limits**: melee families get fixed stats; runes need per-item data (fork, experimental); the rune table is a chest menu, not a custom screen; engraving needs the held-slot scan. |
| Weapon and tool mastery, skills on hotkeys | **Buildable** with per-player storage and the client half (HUD, keys); the server must re-check every skill use. |
| Rune 3D effects per combination | **Partly**: pre-baked variants, particles and displays only; no trails, no held-item aura, no per-player configuration. |
| Brand-new mobs and bosses with their own models and AI | **Not in the fork**; re-skinned vanilla mobs for now. |
| Boss damage scaling with players | **Health** scaling yes; **damage** scaling no. |
| Roads between settlements, spreading corruption | **Runtime-built** only (loaded chunks, 4096 blocks per call). |
| Reputation, quests, economy, NPCs | **Buildable** as code on per-player storage and entity hooks; the quest journal is a chest menu or chat unless custom screens are accepted. |

## Decisions for you

**Decided on 2026-11-29 (see [decisions.md](decisions.md)):** 1 no re-skinned mobs, wait for a complete mob mod system; 2 tag namespace decided after server-side tag reading is verified; 3 runtime roads accepted; 4 corruption needs more design (not accepted yet); 5 effect settings accepted temporarily; 6 gear scope, 7 experimental level and 8 code mod mode accepted as recommended. The list below is the original text, kept for the reasoning.

Each decision has my recommendation.

1. **Mobs.** Accept re-skinned vanilla mobs (invisible vanilla body plus display models) for M3, or wait for upstream entity types. *Recommend:* accept now, design the mob data so a real entity type can replace the body later. Ask upstream for entity types (the spikes list the `mod API:` titles).
2. **Tag namespace** (`docs/architecture.md` uses `rpg:rarity/rare`; one namespace per mod makes a shared `rpg` namespace impossible). Options: (a) shared `c:rarity_<tier>` tags, (b) each owning mod publishes its own tags (for example `rpg_weapons:rarity/rare`), (c) query the owning mod over the message bus. *Recommend:* decide after server-side tag reading is verified on the official API; until then each mod declares rarity and element in its own data and exposes a query.
3. **Roads.** Accept runtime-built roads (paved lazily near players; far roads do not exist until someone goes there), or change design section 11. *Recommend:* accept.
4. **Corruption.** Accept block-level corruption with stored per-chunk tags instead of true biome conversion. *Recommend:* accept.
5. **Effect settings.** Accept a global server setting plus vanilla's Particles slider, cut trails and first-person orbits, and cap the number of rune combinations that get unique effects. *Recommend:* accept; start with pre-baked item-model variants and server-driven particles.
6. **Gear scope.** Accept: melee families get full fixed stats; bow, crossbow, staff, necromancer and bard ship with vanilla handling plus code-side effects until upstream hooks exist; armour runes act on funnelled typed damage only; boss scaling is health only. *Recommend:* accept, and file the upstream `mod API:` issues.
7. **Experimental level.** Everything here is experimental and may break in any release. Accept pinning a Horizon build for M1 and M2, and start the rune table and quest journal as chest menus, adding custom screens later. *Recommend:* accept.
8. **Code mod mode.** WebAssembly (sandboxed, with fuel limits, fewer API items) or native (unsandboxed, players must trust it, registry security review). *Recommend:* WebAssembly wherever the API allows, native only where needed.

## What M1 looks like given M0

- `rpg_weapons`: melee weapon families with fixed stats through the claimed-item hook; six tiers coloured in code; ranged families as vanilla items plus effects.
- `rpg_runes`: claims every weapon and armour id, keeps slots and engraved runes in its own bytes (4 KiB per stack), rune table as a chest menu, slot count by rarity from its own table, replace-enchantments as a documented limit.
- `rpg_armor`: armour sets and runes with the funnelled-damage limit stated.
- Cross-mod access to rune data goes through message queries to `rpg_runes`, not through shared stack bytes.
- The first ticket of M1 should be a hello-world build once the tooling (or the official repo) is available; see issue #28 for the in-game test harness.

## Re-check when the official repo is back

Per-item data and the held-slot problem (spike 2); entity types and displays (3); item-model variants, particles, shader state (4); hotkeys, HUD, custom screens and the client-server channel (5); structure sets, sky/Nether placement, roads and biomes (6); hook list, damage, per-player storage and boss bars (7); the message bus, runtime mod detection and tag reading (8); and the build loop itself (1). Each spike document names the exact questions in its test plan.

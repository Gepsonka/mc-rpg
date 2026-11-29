# Feasibility: what Horizon's mod API allows

Research date: 2026-11-28. Sources: the official docs at playhorizon.dev (Mods and data packs, Make a mod, The manifest, Mod code, Content mods, APIs at a glance, FAQ, How Horizon is built).

**Limits of this research.** The deepest references were not reachable that day: the modding book (hooks, Parts, attachments, client and rendering how-to) and the `horizon-mod-api` rustdoc live in the `horizon-rust/horizon` GitHub repo, which returned 404, and the shader and stability pages on the docs site said they could not be loaded from GitHub. Anything marked **Unverified** is inferred from page titles and summaries. The Phase 0 spikes close these gaps before any subsystem commits to a design.

## What Horizon is

- A clean-room rewrite of Minecraft: Java Edition **26.3** in Rust, with a native client and a dedicated server. Renderer is built on wgpu.
- Needs your own copy of Minecraft: Java Edition 26.3; it contains no Mojang code or assets. Vanilla 26.3 clients can join a Horizon server.
- Young and fast-moving: releases several times a day, version 0.2.x.
- **Java mods do not run.** No Fabric, NeoForge or Forge jars.

## The mod system

All mods ship as one `.hmod` file (a zip with a `horizon-mod.toml` manifest). Mod API version **`api = "0.2"`**, stability **experimental**: it may change in any release.

| Kind | What it is | Safety |
|---|---|---|
| **Content mod** | Data and assets only: blocks, items, recipes, loot tables, tags, models, textures, structures, template pools | Data only |
| **Native mod** | A Rust crate implementing `mod_api::Hooks`, compiled by the launcher on the player's machine | Not sandboxed. Player opts in. Registry listing needs a security review |
| **WebAssembly mod** | The same Rust source built to `mod.wasm`, sandboxed with time and memory limits | Sandboxed |

A mod is native or WebAssembly, never both; a code mod can sit beside a content mod. A WebAssembly mod cannot use the native route or any API item marked *Not on wasm*. Manifest `side` is `client`, `both` or `server`. Mods can declare `[dependencies]` with versions, and a dependency may be `optional = true`. Players on a server must run the same content mods and both-sides code mods as the server.

## Per-subsystem assessment

Legend: **Confirmed** = stated in the docs. **Likely** = the docs name the building block but not the exact capability. **Unverified** = needs a spike. **Risk** marks what could force a redesign.

| Subsystem | Capability | Verdict | Notes and fallback |
|---|---|---|---|
| Whole project | Several independent mods with optional dependencies | **Confirmed** | Manifest `[dependencies]` supports `optional = true` (`extra = { version = "^2", optional = true }`); a missing required mod, version mismatch or cycle stops loading with the reason (docs, spike 01). Spike 08: runtime calls ("call another mod") and load order are named on the official Mod code page but detailed only in the unreachable book (repo still 404); the fork snapshot shows an async byte-message bus (`publish`/`send-to`/`subscribe`, providers start first, no sync calls, no soft ordering, untrusted bytes) — Likely at best, not confirmed against `api = "0.2"`. Fallback: probe/re-probe plus data-first tags and request/response pairs with defaults (see `docs/spikes/08-cross-mod.md`, `docs/contracts.md`) |
| Whole project | Shared code between mods | **Risk** | A `.hmod` packs only its own source (flat zip: manifest, `assets/`, `data/`, `Cargo.toml`, `src/`, `mod.wasm`), so path dependencies on a sibling folder do not travel (docs, spike 01). Spike 08: the fork snapshot offers no shared-code import either, only byte messages between server mods; the official `0.2` surface for it is undocumented, and the only runtime tag read found is fork client-world-only (server readers unverified). Recommendation stands: duplicate tiny enums via data-first tags, guarded by tests; revisit once the tool works (see `docs/spikes/01-tooling.md`, `docs/spikes/08-cross-mod.md`, `docs/contracts.md`) |
| Whole project | Local build loop (tool install, `new`/`check`/`build`, launcher `native-build`) | **Unverified** | Spike 01 attempted 2026-11-28, blocked: at spike time no Rust was on the machine (the maintainer has since installed 1.100.1) and `horizon-rust/horizon` 404s, so the tool cannot be installed and the SDK cannot be fetched; launcher `native-build`/`rust install` paths documented but not run (large downloads). Unblocks with repo access + install approval |
| Whole project | CI/headless (`check --json`, `fits`, headless server) | **Unverified** | Docs shape fits CI (`fits` "for a mod's own scheduled CI", `check --json` for scripts, registry re-runs `check` without executing code), but unrunnable today (tool missing). A game run needs a signed-in account owning Java Edition; whether static checks run without a game install or a GPU is expected but unverified — the docs only say content `build` involves no compiler and `check` runs no mod code. Headless `horizon-server` exists but installs from the same unreachable repo and no Docker image is published. Fallback: none yet |
| `rpg_weapons`, `rpg_armor` | New items with models and textures | **Confirmed** | `data/<id>/horizon/item/<name>.json` copies a vanilla item (`template`), may change `max_stack_size` and `rarity`; models and item models as in a resource pack |
| `rpg_weapons` | Six rarity tiers with green to gold names | **Partly** | The engine has four (`common` to `epic`) and colours the name. We colour all six in code (tooltip or name text) |
| `rpg_weapons` | Fixed stats (damage, speed) | **Unverified** | Content items change only stack size and rarity. Stats come from code (attack hooks) or from vanilla components if exposed (spike 07 checks combat hooks) |
| `rpg_weapons` | Necromancer and bard weapons | **Likely** | Item plus use hooks. Summoning needs entity spawning and ally AI (see `rpg_mobs`) |
| `rpg_runes` | **Per-item data** (slots, engraved runes) | **Risk, unverified** | Official docs name attachments for player/entity/block entity/chunk/level only; fork snapshot shows `item-hooks` bytes per stack (experimental, api 0.3), saved/synced with the stack (spike 02). Fallbacks: pre-baked variants (does not scale), player-keyed data (dupe-prone) |
| `rpg_runes` | Replacing vanilla enchantments | **Risk, unverified** | Fork has no hook to block enchanting or anvil/grindstone work and no way to strip enchants (spike 02); needs a `mod API:` addition. Fallback: leave enchanting active or refuse engraving on enchanted items |
| `rpg_runes` | Rune table block and its screen | **Unverified** | Block is content; fork snapshot shows the click-to-menu loop via `item-hooks` (experimental, api 0.3) + `menus` chest menus on any client, full `ui` screen needs the client half (spike 02). Fallback: a vanilla container menu |
| `rpg_armor` | Armour runes and stat effects | **Risk, unverified** | Depends on per-item data and damage hooks; fork snapshot shows bytes + `hurt` armour hook (experimental, api 0.3) but only for funnelled typed damage, not mob melee/arrows/PvP, and only the claiming mod reads the bytes (spike 02). Fallback: flat armour-set bonuses without per-hit reaction |
| `rpg_mastery` | Per-player persistent mastery | **Likely** | Attachments on the player; hooks on attack, kill and block break (tools) |
| `rpg_skills` | Hotkeys and skill icons | **Unverified** | Client key reading is documented. Client-to-server messages, custom HUD and icons are not described. Server must re-check every skill use |
| `rpg_fx` | 3D effects on held items | **Risk** | Fork snapshot shows: client code draws HUD 2D shapes only, world-space client drawing is planned not present; server-side vanilla particles (128/call, 500 each, 32-block range, no trails) and display entities (1024/mod, cells-style orbits, ride mobs only never players/hands) are fork api 0.3 experimental, not confirmed for official 0.2. Content item-model variants are the cheap fallback, but no API shown writes the driving value onto a stack, and pre-baked files do not scale to generated combinations. Trails are not possible (fork snapshot only, not confirmed for 0.2); the held item has no attach point (fork snapshot only, not confirmed for 0.2); per-player effect toggles are not possible because the effect APIs are dimension-wide, although a client preference can reach the server half over the fork's network channel (fork snapshot only, not confirmed for 0.2): configuration is a global server flag plus the vanilla Particles slider. Shader packs are player-side (official 0.2; 0.1 packs no longer load), not mod-shippable. Fallback: small fixed variant set, server particles, displays for signature auras; shaders out of scope. See `docs/spikes/04-client-fx.md` |
| `rpg_regions` | Strength by distance from spawn | **Unverified** | Strength mapping is pure code (tested example in `docs/spikes/06-worldgen/`); distance-from-spawn needs a spawn query the official docs do not show — fork snapshot only, not confirmed for 0.2. Fallback: own origin in saved-data (fork) or a chunk-or-level attachment (official) |
| `rpg_regions` | Corruption spread and visuals | **Unverified** | Block changes exist only in the fork's experimental 0.3 world capability — fork snapshot only, not confirmed for 0.2; no biome rewrite in the API read. Fallback: block-level corruption plus stored region tags with particle/sound visuals |
| `rpg_loot` | Scaled loot | **Likely** | Loot tables are confirmed in content mods; scaling by region needs code |
| `rpg_mobs` | New entity types with own models and AI | **Risk** | No new entity types, models, AI goals or attributes: the fork snapshot (b98aa12, `horizon:mods@0.1.0`) spawns vanilla kinds only (unknown kind is an error), offers `no_ai` + per-tick `teleport`/`push` steering instead of goals, and only health-at-spawn as a stat; official 0.2 details (Parts for entities) are behind the unreachable book (spike 03). Conflicts with design §9 ("not re-skins"): maintainer chooses re-skin vs waiting for upstream. Fallback (Likely, needs in-game confirm): marked invisible vanilla mobs + `displays` overlays (custom blocky item models; clients need that content mod, vanilla clients see at most the base) + hurt divisor + biome-driven manual spawning; no natural spawn rules, no non-player-damage hooks. Fork capabilities used are server mods, `api = "0.3"`, experimental, `side = "server"` |
| `rpg_bosses` | Phases, arenas, summoning, scaling with nearby players | **Likely** | Phases (tick + health thresholds), arenas (`set-blocks`), summoning (`spawn` adds; not from mid-tick damage hooks), per-player scaling (`players.online()`) all assemblable on the fork `entities`/`effects`/`menus` capabilities (server mods, `api = "0.3"`, experimental; spike 03, needs in-game confirm against official 0.2). No boss-bar API in the snapshot — fallback: nameplate + chat + effects. Depends on the `rpg_mobs` fallback above |
| `rpg_npcs` | NPCs with dialogue and trade | **Likely** | Villager-kind mobs with `takes_use` + `entity_used` right-click hook, chat dialogue and vanilla-visible chest-menu shops (fork-described shape, read not run; server, `api = "0.3"`, experimental; needs in-game confirm against official 0.2). Custom-model bodies need the content mod on the client (vanilla clients see at most the base). Custom dialogue UI unverified (spike 05); fallback chat and menus (spike 03) |
| `rpg_economy` | Gold currency | **Confirmed** | An item from a content mod. Shops need menu or interaction hooks |
| `rpg_reputation` | Local reputation, crime detection | **Likely** | Per-player attachment plus damage, theft and container hooks |
| `rpg_quests` | Quest engine, notice boards | **Likely** | Code, per-player attachments, block and NPC interaction |
| `rpg_quests` | Journal UI | **Unverified** | Custom screen unverified. Fallback: a written book or chat output |
| `rpg_settlements` | Villages, towns, castles | **Confirmed** | Content mods can carry structures, template pools and structure sets and extend vanilla village pools (official docs); spacing/separation/salt and biome tags are fork snapshot only, not confirmed for 0.2 |
| `rpg_settlements` | Roads and signposts connecting settlements | **Risk** | No worldgen roads between structures and no generation hook in the API read. Fallback: streets as pool pieces inside a settlement, inter-settlement roads paved at runtime by a tick hook (loaded chunks only; fork snapshot only, not confirmed for 0.2); signpost text unverified |
| `rpg_dungeons` | Underground dungeons, procedural via jigsaw pools | **Confirmed** | Template pools give procedural layouts (official docs); jigsaw assembly is fork snapshot only, not confirmed for 0.2. Single-element pools are the handcrafted fallback |
| `rpg_dungeons` | Sky and hell dungeons, boss lairs, keys | **Unverified** | Structure sets are official content-mod cargo; high-altitude starts and Nether placement are fork snapshot only, not confirmed for 0.2. No runtime structure-locate query in the API read. Keys are items plus hooks |
| `rpg_story` | Campaign logic | **Likely** | Code on top of the other mods |
| All | Multiplayer | **Confirmed** | A client whose content mods differ from the server's is refused on join |

## Constraints to design around

1. **The mod API is experimental and pinned to Nightly builds.** Expect breakage. We pin a build and upgrade on purpose.
2. **No data-pack worldgen, loot, recipes or advancements.** Data packs support only functions, predicates and item modifiers today. Custom content goes through content mods.
3. **Content-mod blocks and items are template-based.** Behaviour needs code.
4. **Native mods are not sandboxed.** Prefer WebAssembly where the API allows.
5. **Licence.** The docs disagree: the FAQ says MIT, "How Horizon is built" says LGPL-3.0-or-later for new work. Check the repo before choosing ours.
6. **Missing API.** The docs ask for an issue on `horizon-rust/horizon` titled `mod API: …`.

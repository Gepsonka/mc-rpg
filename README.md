# Horizon RPG (working title)

A fantasy action-RPG overhaul for **[Horizon](https://playhorizon.dev)**, the Rust reimplementation of Minecraft: Java Edition 26.3. It takes its feel from *Valheim* and *Dragonwilds*: weapon-driven progression, a world worth exploring, and dungeons and bosses that matter.

> **Status:** planning. Nothing is built yet. This README holds the design goals and the result of the API feasibility research (last updated 2026-11-28). Treat the feasibility section as the source of truth for what we can promise.

---

## 1. Vision

You are not locked into a class. You pick up a weapon and your playstyle grows out of it.

| Pillar | Summary |
|---|---|
| **Weapon mastery, not classes** | Using a weapon type raises your mastery in it and unlocks that weapon family's skills. Swap weapons freely. |
| **Rarity** | Weapons come in tiers (Common → Epic in the engine, with extra tiers carried by our own naming/colour). |
| **Runes** | Weapons have rune slots. Runes sit next to (or instead of) vanilla enchantments. |
| **Rune combinations = unique visuals** | Each combination of engraved runes gives the weapon its own 3D effect, kept in Minecraft's blocky art style. |
| **Story and quests** | A basic main storyline plus side questlines. |
| **World content** | New dungeons, mobs, bosses, and both hostile and friendly places: huge castles, small towns, villages. |

### Feature list

- Basic storyline
- Questlines
- New weapons with rarity
- Runes on weapons (instead of, or alongside, enchantments)
- Skills for every weapon and playstyle
- No locked classes, only weapon mastery
- 3D effects for rune-engraved weapons (one per rune combination)
- New dungeons
- New mobs
- New bosses
- New friendly and hostile environments (castles, towns, villages)

---

## 2. Feasibility research: what Horizon's mod system can do

Sources: the official docs at playhorizon.dev (Mods and data packs, Make a mod, The manifest, Mod code, Content mods, APIs at a glance, FAQ, How Horizon is built). All were read on 2026-11-28.

**Limits of this research.** The deepest references were not reachable that day: the *modding book* (hooks, Parts, attachments, client/rendering how-to) and the `horizon-mod-api` rustdoc live in the `horizon-rust/horizon` GitHub repo, which returned 404, and the shader and stability pages on the docs site said they could not be loaded from GitHub. Anything below marked **Unverified** is inferred from page titles and summaries. **Phase 0 (section 6) exists to close these gaps before we commit to a design.**

### 2.1 What Horizon is

- A clean-room rewrite of Minecraft: Java Edition **26.3** in Rust, with a native client and a dedicated server (`horizon-server`). Renderer is built on wgpu.
- Needs your own copy of Minecraft: Java Edition 26.3; it contains no Mojang code or assets.
- Vanilla 26.3 clients can join a Horizon server. Horizon saves use vanilla's world format.
- Young and fast-moving: new releases several times a day, version 0.2.x, tested by differential "harnesses" against the real game.
- **Java mods do not run.** No Fabric, NeoForge or Forge jars. Horizon has its own mod system.

### 2.2 The mod system

All mods ship as one `.hmod` file (a zip with a `horizon-mod.toml` manifest). Mod API version is **`api = "0.2"`** and its stability level is **experimental**: it may change in any release.

| Kind | What it is | Safety |
|---|---|---|
| **Content mod** | Data and assets only, no code: blocks, items, recipes, loot tables, tags, models, textures, structures, template pools. | Data only |
| **Native mod** | A Rust crate implementing `mod_api::Hooks`. The launcher compiles it on the player's machine against the prebuilt game. | **Not sandboxed**: runs with the player's rights. Player must opt in. Registry listing needs a security review. |
| **WebAssembly mod** | The same Rust source built to `mod.wasm` and run in a sandbox with time and memory limits. | Sandboxed |

A single mod is either native or WebAssembly, never both, but a code mod can sit beside a content mod. A WebAssembly mod cannot use the "native route" or any API item the reference marks *Not on wasm*.

Tooling: `cargo horizon-mod new | build | check | run | update | hooks`. Needs Rust 1.95+. A code mod is pinned to a specific game build (the Nightly); `cargo horizon-mod update` shows what a newer build breaks.

Manifest `side` can be `"client"`, `"both"` or `"server"`. Players on a server must run the same content mods and any both-sides code mods as the server.

### 2.3 Feature-by-feature assessment

Legend: **Confirmed** = stated in the docs. **Likely** = the docs name the building block but not the exact capability. **Unverified** = needs Phase 0 to confirm. **Gap** = the docs say it does not exist today.

| # | Feature | Verdict | What we know | Plan / fallback |
|---|---|---|---|---|
| 1 | **Weapons** (new items) | **Confirmed** | A content-mod item is `data/<id>/horizon/item/<name>.json` that copies a vanilla item (`"template"`) and can change `max_stack_size` (1–99) and `rarity`. Models, item models, textures, recipes and loot tables use vanilla 26.3 formats. | Weapons are template items (swords, axes, bows, tridents, etc.) with custom models and textures. |
| 2 | **Rarity** | **Partly confirmed** | The engine supports exactly four: `common`, `uncommon`, `rare`, `epic`, which set the item-name colour. | Map our tiers onto these four, and add more (Legendary, Mythic) through our own tooltip text and naming colours in code. Tooltips in Horizon still lack attribute lines (known issue), so verify. |
| 3 | **Custom weapon stats** (damage, speed, scaling) | **Unverified** | Content-mod items change only stack size and rarity. Stats must come from code, or from vanilla item components if the API exposes them. | Hooks on attack/damage events that modify damage by weapon id and attached data. |
| 4 | **Runes engraved on items** | **Unverified: biggest risk** | The docs list data attachments for "a player, an entity, a block entity, a chunk or a level". **Item stacks are not on that list.** | Verify whether item stacks accept per-stack data (vanilla components or an attachment). If not: (a) rune combinations as pre-baked item variants (does not scale), or (b) store rune data on the player keyed by an item instance id. |
| 5 | **Skills and weapon mastery** | **Likely** | Per-player persistent data (attachments), event hooks (the API names hooks by their NeoForge, Fabric and Paper equivalents), commands, and client key reading are all documented. | Mastery XP and unlocked skills stored on the player. Skills triggered by key binds (client) validated on the server. Needs client↔server messaging to be confirmed. |
| 6 | **3D effects per rune combination** | **Unverified: second biggest risk** | Docs list "Draw, play sounds, read keys" under *Client, rendering and sound*. There is a **Shader API 0.2** (WGSL packs). But shader packs were pulled on 2026-10-24 over a licensing issue and are being rewritten, (the shader API page itself did not load). Custom particles and held-item rendering hooks are not described. | Tier the ambition: (1) rune-specific item models via vanilla item model definitions (`assets/<id>/items/*.json`), (2) server-driven vanilla particles and sounds, (3) client-side drawing hooks if exposed, (4) shader effects last. All tiers stay in the blocky style. |
| 7 | **Dungeons, castles, towns, villages** | **Confirmed (structures)** | Content mods can carry **structures, template pools and structure sets**, and can add pieces to vanilla villages or to other mods' pools. World generation is listed as content-mod territory. | Build structures as vanilla-format templates. Custom biomes and dimensions were not mentioned: **Unverified**. |
| 8 | **New mobs** | **Unverified** | `entity types` are a recognised category (a client with a different set is refused on join) and Parts can give "your own blocks, items or entities behaviour". But content mods have **no entity definition format**, and the Java-mod carry-over page lists mobs as something that does *not* carry over. | Phase 0 must find out if code mods can register new entity types, with models and AI. Fallback: re-skinned/re-tuned vanilla mobs driven by hooks. |
| 9 | **Bosses** | **Unverified** | Same dependency as mobs, plus boss bars and phased fights via hooks. | Start from vanilla mobs with scripted phases, health bars and arena structures. |
| 10 | **Friendly NPCs** (townsfolk, quest givers) | **Likely** | Villagers exist in vanilla; hooks on player interaction would let us attach dialogue and quest state. | Interaction hook → dialogue in chat or a GUI. Custom GUI screens: Unverified. |
| 11 | **Storyline and quests** | **Likely** | No quest system exists in Horizon. Everything is ours: quest data in our own format, per-player progress in attachments, triggers from hooks (kill, enter structure, pick up item, talk to NPC). | Data-driven quest definitions loaded by the code mod. |
| 12 | **Multiplayer** | **Confirmed** | Dedicated servers run content mods and, from a launcher-exported server build, native mods. A client whose content mods differ from the server's is refused on join, so vanilla clients are unlikely to get into a modded world. | We target modded clients only. |

### 2.4 Constraints to design around

1. **The mod API is experimental (`api = "0.2"`) and pinned to Nightly builds.** Expect breakage. We will pin a build and upgrade on purpose.
2. **No data-pack worldgen, loot, recipes or advancements.** Data packs support only functions, predicates and item modifiers today. Custom recipes, loot and structures must go through **content mods**.
3. **Content-mod blocks and items are template-based.** Blocks copy a vanilla block's behaviour. Items copy a vanilla item. New *behaviour* needs code.
4. **Native mods are not sandboxed.** If we need native, players must trust us, and registry listing needs a source security review. Prefer WebAssembly where the API allows.
5. **Horizon licence.** The project's own docs disagree: the FAQ says MIT, the "How Horizon is built" page says LGPL-3.0-or-later for new work. Check the repo licence before we pick ours.
6. **Missing API?** The docs ask for an issue on `horizon-rust/horizon` titled `mod API: …`. We may need to do this for entities and item data.

---

## 3. Game design (draft)

### 3.1 Weapon mastery

- Weapon families: sword, greatsword, axe, spear, bow, crossbow, staff, dagger, mace, shield (provisional).
- Using a family earns mastery XP for that family. Mastery levels unlock **active skills** (key-bound, cooldown or resource based) and **passives**.
- No class selection, no locked skills. Everything is earned by use.
- Skills are data-driven (id, family, mastery level, cost, effect) so new ones can be added without code changes where possible.

### 3.2 Rarity

Common, Uncommon, Rare, Epic map directly to the engine. Legendary and Mythic are layered on top with our own naming colour and tooltip. Rarity controls rune slot count and base stat roll.

### 3.3 Runes

- Runes are found, crafted, or dropped by bosses, and engraved at a rune table (new block, content mod).
- A weapon has 1–4 slots by rarity. A rune can add stats, skill modifiers or elemental damage, and can replace a vanilla enchantment slot or sit beside it.
- **Each rune combination produces a unique 3D effect** (see 2.3 #6). Plan: effect = f(set of runes), generated from a small catalogue of building blocks (glow, trail, orbiting cubes, particle burst, colour palette) so we do not hand-author every combination. Order-sensitive or order-insensitive: to decide in design.

### 3.4 Story and quests

A short main storyline (placeholder outline in `docs/story.md`, to be written) gives the world a reason to exist: a fallen kingdom, a spreading corruption, and a chain of castles and dungeons that lead to the final boss. Side questlines come from towns and villages.

### 3.5 World content

| Type | Examples (placeholder) |
|---|---|
| Friendly | Hamlets, market towns, a walled capital, roadside camps |
| Hostile | Ruined castles, bandit forts, crypts, caves, corrupted groves |
| Dungeons | Multi-room, loot-gated, with a boss at the end |

---

## 4. Proposed architecture

Three packages, so each can be updated and reviewed on its own terms:

```
horizon-rpg/
├── rpg-content/        Content mod (data + assets only, no code)
│   ├── horizon-mod.toml   side = "both"
│   ├── data/rpg/horizon/item/       weapon definitions (template + rarity)
│   ├── data/rpg/horizon/block/      rune table, altars
│   ├── data/rpg/recipe/ loot_table/ tags/
│   ├── data/rpg/…structures/ template pools/ structure sets   (dungeons, castles, towns)
│   └── assets/rpg/…                 models, textures, item models, lang
├── rpg-core/           Code mod (Rust, mod_api::Hooks), WebAssembly if possible
│   ├── horizon-mod.toml   side = "both", [dependencies] rpg-content
│   └── src/            mastery, skills, runes, quests, boss logic, tooltips
└── rpg-fx/             Optional client code mod: rune visual effects, HUD, key binds
```

Source code layout in this repo will follow the same split, with `docs/` for design notes and `tools/` for generators (structure pieces, rune effect tables, texture helpers).

---

## 5. Getting started (once Phase 0 is done)

Prerequisites: your own copy of Minecraft: Java Edition 26.3, the Horizon launcher with an instance, and Rust 1.95 or newer.

```powershell
cargo install --locked --git https://github.com/horizon-rust/horizon cargo-horizon-mod
cargo horizon-mod new rpg-content            # content mod
cargo horizon-mod new rpg-core --template wasm   # or --template native
```

Try a content mod without packaging it: in the launcher's Settings, put `--dev-mod "C:\path\to\rpg-content"` in *Game arguments*, then press Play. Build a shareable file with `cargo horizon-mod build` and check it with `cargo horizon-mod check target/horizon-mod/<id>.hmod`.

Native mods are built with `horizon-launcher native-build . --instance "<name>" --trust-native-code`. Use `cargo horizon-mod hooks <text>` to search the pinned build's hooks offline.

---

## 6. Roadmap

### Phase 0: API spikes (do first, answers the unverified rows)
- [ ] Read the modding book and the `horizon-mod-api` rustdoc, or retry when the repo is reachable
- [ ] Can an item stack carry custom data (needed for runes)? How is it persisted and synced to the client?
- [ ] Can a code mod register a new entity type with its own model, AI and attributes?
- [ ] Which client rendering hooks exist: held-item drawing, custom particles, HUD, key binds, client↔server messages?
- [ ] Can a content mod add biomes, or only structures?
- [ ] Hello-world: content mod with one weapon and one structure, plus a native/wasm mod that logs an attack event
- [ ] File `mod API:` issues for any blockers

### Phase 1: Vertical slice
One weapon family with mastery levels and two skills, three runes, a rune table, one small village, one dungeon with a boss.

### Phase 2: Systems
Full rarity and rune system, quest engine, NPC dialogue, tooltips, rune effect catalogue.

### Phase 3: Content
More weapon families, mobs and bosses, castles and towns, main storyline.

### Phase 4: Polish and release
Balance, performance, registry submission (needs a security review if native), documentation.

---

## 7. Open questions

1. Do we need new entity types, or are re-skinned and scripted vanilla mobs enough for launch?
2. Are runes limited to one list per weapon, or can they be swapped and removed?
3. Should skills cost stamina, mana, or only use cooldowns?
4. Singleplayer first, or multiplayer from day one?
5. Native versus WebAssembly, once we know what the API allows.

---

## 8. References

- [Horizon docs: Mods and data packs](https://playhorizon.dev/docs/mods)
- [Make a mod](https://playhorizon.dev/docs/make-a-mod), [The manifest](https://playhorizon.dev/docs/mod-manifest), [Mod code](https://playhorizon.dev/docs/mod-code), [Content mods](https://playhorizon.dev/docs/content-mods)
- [APIs at a glance](https://playhorizon.dev/docs/apis), [FAQ](https://playhorizon.dev/docs/faq), [How Horizon is built](https://playhorizon.dev/docs/how-horizon-is-built)
- Source: `horizon-rust/horizon` on GitHub (was returning 404 during research)

*Horizon is an unofficial fan project, not affiliated with Mojang Studios or Microsoft. This mod will be too.*

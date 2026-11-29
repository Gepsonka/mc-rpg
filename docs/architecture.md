# Architecture: one standalone mod per subsystem

**Rule:** every big subsystem is its own mod, and each can be installed and used **alone**. Nothing in the project is a hidden "core" that the others need. Mods may cooperate when both are installed, and must degrade gracefully when the other is absent.

The one exception is `rpg_story`, the campaign that ties the others into a game: it is allowed to require them.

## The mods

Folder = mod id (lowercase `a-z0-9_`, which is also the namespace of its items, blocks and data). Milestones are in [roadmap.md](roadmap.md).

| Mod id | What it is | Works alone as | Optional integrations | Milestone |
|---|---|---|---|---|
| `rpg_weapons` | All weapon families (sword, greatsword, axe, spear, bow, crossbow, staff, dagger, mace, shield, **necromancer weapon**, **bard instrument**), six rarity tiers (common green to mythic gold), fixed stats | A weapon pack for any server; works with vanilla enchantments | `rpg_runes` (slots by rarity), `rpg_mastery`, `rpg_skills`, `rpg_fx` | M1 |
| `rpg_armor` | Armour sets in the same six tiers, fixed stats | An armour pack | `rpg_runes` (armour runes), `rpg_fx` | M1 |
| `rpg_runes` | Runes, rune table, slots, engraving and removal, elemental runes (earth, water, fire, blood, sun, void, …). Replaces vanilla enchantments | A rune system for any weapon or armour, including vanilla ones | `rpg_weapons` and `rpg_armor` (slot counts by rarity), `rpg_skills` (elements change skills), `rpg_fx`, `rpg_loot` | M1 |
| `rpg_mastery` | Weapon and tool mastery from use and kills, mastery books. **No XP, no player levels** | Mastery for vanilla weapons and tools | `rpg_skills` (unlocks), `rpg_weapons` | M2 |
| `rpg_skills` | Hotkey skill framework: icons, cooldowns, other resources, skills registered by other mods | The framework plus a small skill set for vanilla weapons | `rpg_mastery` (unlock gating), `rpg_runes` (elements), `rpg_weapons` | M2 |
| `rpg_fx` | Generated 3D effects on items from rune sets: glowing blades, orbiting cubes, trails, particles, auras. Always visible, configurable | An effects library driven by item data | `rpg_runes` (effect from the rune set) | M2 |
| `rpg_regions` | Region map, strength tiers rising with distance from spawn, corruption levels and spread | Region-based difficulty scaling for vanilla mobs | `rpg_mobs`, `rpg_loot`, `rpg_settlements` | M3 |
| `rpg_loot` | Strength-scaled loot: rune and weapon rarity follow the strength of the source | Scaled drops for vanilla chests and mobs | `rpg_regions`, `rpg_runes`, `rpg_weapons` | M3 |
| `rpg_mobs` | New mobs with their own models and AI, themed per zone | A bestiary that spawns in vanilla biomes | `rpg_regions` (spawning, scaling), `rpg_loot` | M3 |
| `rpg_npcs` | NPC framework: models, dialogue, trade, schedules, interaction | An NPC library driven by dialogue files | `rpg_quests`, `rpg_economy`, `rpg_reputation` | M4 |
| `rpg_economy` | Gold currency, shops, price rules | Gold and shops for any server | `rpg_reputation` (prices), `rpg_npcs` | M4 |
| `rpg_reputation` | Local reputation from hostile to overly friendly, crime detection with a range, guard reactions | A reputation system for vanilla villages | `rpg_quests`, `rpg_npcs`, `rpg_settlements` | M4 |
| `rpg_quests` | Quest engine, regional chains, local side quests (kill, collect, deliver for gold), notice boards, journal UI | A quest system with a journal | `rpg_npcs`, `rpg_economy`, `rpg_reputation`, `rpg_regions` | M4 |
| `rpg_settlements` | Villages, towns, city fortresses, castles (normal and corrupted), roads and signposts | Medieval structures spawning in vanilla worlds | `rpg_npcs` (inhabitants), `rpg_regions`, `rpg_reputation` | M5 |
| `rpg_dungeons` | Underground, sky and hell dungeons; handcrafted and procedural; boss lairs; keys | Dungeons that spawn in vanilla worlds | `rpg_mobs`, `rpg_loot`, `rpg_bosses`, `rpg_regions` | M5 |
| `rpg_bosses` | Boss framework: phases, arenas, summoning, scaling with nearby players | A boss pack | `rpg_dungeons`, `rpg_loot`, `rpg_story` | M6 |
| `rpg_story` | The corruption campaign: regional chains, the boss drop chain, lore books | Needs the others (the one allowed exception) | all | M6 |

A modpack (`packs/horizon-rpg`, later) installs them all together.

## Rules every mod follows

1. **Standalone.** It loads, runs and is useful with none of the other `rpg_*` mods installed. The "Works alone as" column is a promise, and a test.
2. **Optional integration only.** A dependency on another `rpg_*` mod is declared `optional = true` in `horizon-mod.toml`, and the code checks at runtime that the other mod is present. Absent means a documented fallback, never a crash.
3. **No reaching into another mod's internals.** Mods talk through the contracts below.
4. **Own namespace.** Items, blocks, entities, data and lang keys live under the mod id. Two mods must never own the same namespace.
5. **Own docs, tests and version.** Each mod folder has a README that says what it does alone, what it does with each partner, and its version.
6. **Own side.** `side` in the manifest is chosen per mod (`both` for anything that adds content, `client` for pure visuals, `server` for pure logic).
7. **Code that needs no game stays testable.** Formulas, tables and state machines are plain Rust functions with unit tests.

## Cross-mod contracts

Contracts are **data first**, code second, so a mod needs to know as little as possible about another. The details are written in `docs/contracts.md` as the first integrations are built; the intended shapes are:

| Contract | Idea |
|---|---|
| **Rarity** | Six ids: `common`, `uncommon`, `rare`, `epic`, `legendary`, `mythic`. **Provisional (decision 2, [decisions.md](decisions.md)):** the tag ids are not fixed. A shared `rpg:` namespace is impossible (one namespace per mod), and server-side tag reading is unverified on the official API. Until it is verified, each mod declares an item's rarity in its own data and exposes a query. See the draft in [contracts.md](contracts.md). |
| **Element** | Element ids (`earth`, `water`, `fire`, `blood`, `sun`, `void`, …) as ids, so runes, skills, mobs and effects agree on names. **Provisional:** same rule as rarity (declared in each mod's own data plus a query until tag reading is verified). |
| **Item data** | Per-item data (rune slots, engraved runes) lives under the owning mod's namespace. Whether Horizon allows per-item data is the biggest open API question (see [feasibility.md](feasibility.md)). |
| **Region strength** | `rpg_regions` exposes a strength value for a position; `rpg_loot` and `rpg_mobs` read it if installed and use vanilla-like defaults if not. |
| **Events** | Mods call each other through Horizon's mod-to-mod calls ("call another mod") or shared tags and data, never through reaching into internals. |

### Shared code

A `.hmod` file contains only its own `Cargo.toml`, `src/` and data, so a path dependency on a sibling folder will **not** be packed. Plain shared types (the rarity and element enums, for example) therefore need one of: a tiny published crate, a git dependency, or a small amount of deliberate duplication guarded by tests. This is decided in the Phase 0 tooling spike.

## Repository layout

```
mc-rpg/
├── README.md
├── docs/
│   ├── design.md          game design (the maintainer's decisions)
│   ├── architecture.md    this file
│   ├── feasibility.md     what the Horizon mod API allows
│   ├── roadmap.md         milestones and order
│   ├── contracts.md       cross-mod contracts (written as they are built)
│   └── spikes/            findings of the Phase 0 API spikes
├── mods/
│   ├── rpg_weapons/       one folder per mod: README.md, later horizon-mod.toml, src/, assets/, data/
│   ├── rpg_armor/
│   └── …                  (all mods above)
├── packs/
│   └── horizon-rpg/       the modpack that installs everything (later)
├── tools/                 generators and helpers (later)
└── .claude/skills/orchestrate/   the agent orchestration skill
```

# rpg_quests: Quests and journal

> **Status:** planning. Nothing is implemented yet. Milestone **M4** in the [roadmap](../../docs/roadmap.md).

## What it is

A quest engine with regional chains and Witcher-style local side quests (kill, collect, deliver for gold), notice boards and a journal UI. Rewards are items, runes, gold and reputation, never XP.

## Works alone as

A quest system with a journal.

This mod must load and be useful with no other `rpg_*` mod installed (see [architecture](../../docs/architecture.md)).

## Optional integrations

rpg_npcs (quest givers), rpg_economy (gold rewards), rpg_reputation (reputation rewards), rpg_regions (regional chains)

Every integration is optional: if the other mod is missing, this one falls back to documented defaults.

## Design

See [docs/design.md](../../docs/design.md), section "2. Quests".

## Layout (once built)

```
rpg_quests/
├── horizon-mod.toml   manifest (id = "rpg_quests", api = "0.2")
├── Cargo.toml         code mods only
├── src/               code mods only
├── data/rpg_quests/          data (items, recipes, loot, structures)
└── assets/rpg_quests/        models, textures, lang
```

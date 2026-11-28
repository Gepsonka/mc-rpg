# rpg_settlements: Settlements and castles

> **Status:** planning. Nothing is implemented yet. Milestone **M5** in the [roadmap](../../docs/roadmap.md).

## What it is

Hamlets, villages, towns, big city fortresses and castles (normal friendly ones and corrupted ones), joined by roads with signposts at reasonable distances.

## Works alone as

Medieval structures that spawn in vanilla worlds.

This mod must load and be useful with no other `rpg_*` mod installed (see [architecture](../../docs/architecture.md)).

## Optional integrations

rpg_npcs (inhabitants), rpg_regions (corruption), rpg_reputation (local range)

Every integration is optional: if the other mod is missing, this one falls back to documented defaults.

## Design

See [docs/design.md](../../docs/design.md), section "11. Settlements and reputation".

## Layout (once built)

```
rpg_settlements/
├── horizon-mod.toml   manifest (id = "rpg_settlements", api = "0.2")
├── Cargo.toml         code mods only
├── src/               code mods only
├── data/rpg_settlements/          data (items, recipes, loot, structures)
└── assets/rpg_settlements/        models, textures, lang
```

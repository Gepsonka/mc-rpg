# rpg_regions: Regions and corruption

> **Status:** planning. Nothing is implemented yet. Milestone **M3** in the [roadmap](../../docs/roadmap.md).

## What it is

A region map with strength tiers rising with distance from spawn, and corruption levels and spread.

## Works alone as

Region-based difficulty scaling for vanilla mobs.

This mod must load and be useful with no other `rpg_*` mod installed (see [architecture](../../docs/architecture.md)).

## Optional integrations

rpg_mobs (spawning and scaling), rpg_loot (drop strength), rpg_settlements (corrupted or normal castles)

Every integration is optional: if the other mod is missing, this one falls back to documented defaults.

## Design

See [docs/design.md](../../docs/design.md), section "9. Mobs, 1. Storyline".

## Layout (once built)

```
rpg_regions/
├── horizon-mod.toml   manifest (id = "rpg_regions", api = "0.2")
├── Cargo.toml         code mods only
├── src/               code mods only
├── data/rpg_regions/          data (items, recipes, loot, structures)
└── assets/rpg_regions/        models, textures, lang
```

# rpg_mobs: Mobs

> **Status:** planning and **blocked**: the maintainer decided (2026-11-29, [decisions.md](../../docs/decisions.md)) not to build re-skinned vanilla stand-ins, so this mod waits for a complete mob mod system upstream. Nothing is implemented yet. Milestone **M3** in the [roadmap](../../docs/roadmap.md).

## What it is

New mobs with their own models and AI, themed per zone and scaling with distance from spawn.

## Works alone as

A bestiary that spawns in vanilla biomes.

This mod must load and be useful with no other `rpg_*` mod installed (see [architecture](../../docs/architecture.md)).

## Optional integrations

rpg_regions (spawning and scaling), rpg_loot (drops)

Every integration is optional: if the other mod is missing, this one falls back to documented defaults.

## Design

See [docs/design.md](../../docs/design.md), section "9. Mobs".

## Layout (once built)

```
rpg_mobs/
├── horizon-mod.toml   manifest (id = "rpg_mobs", api = "0.2")
├── Cargo.toml         code mods only
├── src/               code mods only
├── data/rpg_mobs/          data (items, recipes, loot, structures)
└── assets/rpg_mobs/        models, textures, lang
```

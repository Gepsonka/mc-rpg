# rpg_bosses: Bosses

> **Status:** planning and **blocked**: the maintainer decided (2026-11-29, [decisions.md](../../docs/decisions.md)) not to build re-skinned vanilla stand-ins, so this mod waits for a complete mob mod system upstream. Nothing is implemented yet. Milestone **M6** in the [roadmap](../../docs/roadmap.md).

## What it is

A boss framework: phases, arenas, summoning by the player, and scaling with the number of nearby players. Each boss drops something needed for the next.

## Works alone as

A boss pack with drops.

This mod must load and be useful with no other `rpg_*` mod installed (see [architecture](../../docs/architecture.md)).

## Optional integrations

rpg_dungeons (lairs), rpg_loot (drops), rpg_story (the drop chain)

Every integration is optional: if the other mod is missing, this one falls back to documented defaults.

## Design

See [docs/design.md](../../docs/design.md), section "10. Bosses".

## Layout (once built)

```
rpg_bosses/
├── horizon-mod.toml   manifest (id = "rpg_bosses", api = "0.2")
├── Cargo.toml         code mods only
├── src/               code mods only
├── data/rpg_bosses/          data (items, recipes, loot, structures)
└── assets/rpg_bosses/        models, textures, lang
```

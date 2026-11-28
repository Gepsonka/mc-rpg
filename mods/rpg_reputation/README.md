# rpg_reputation: Reputation

> **Status:** planning. Nothing is implemented yet. Milestone **M4** in the [roadmap](../../docs/roadmap.md).

## What it is

Local reputation from hostile to overly friendly, crime detection with a range, and guard reactions. Stealing and hurting locals lowers it, local quests raise it.

## Works alone as

A reputation system for vanilla villages.

This mod must load and be useful with no other `rpg_*` mod installed (see [architecture](../../docs/architecture.md)).

## Optional integrations

rpg_quests (raises reputation), rpg_npcs (reactions), rpg_settlements (local range)

Every integration is optional: if the other mod is missing, this one falls back to documented defaults.

## Design

See [docs/design.md](../../docs/design.md), section "11. Settlements and reputation".

## Layout (once built)

```
rpg_reputation/
├── horizon-mod.toml   manifest (id = "rpg_reputation", api = "0.2")
├── Cargo.toml         code mods only
├── src/               code mods only
├── data/rpg_reputation/          data (items, recipes, loot, structures)
└── assets/rpg_reputation/        models, textures, lang
```

# rpg_economy: Gold and trade

> **Status:** planning. Nothing is implemented yet. Milestone **M4** in the [roadmap](../../docs/roadmap.md).

## What it is

A gold currency, shops and price rules.

## Works alone as

Gold and shops for any server.

This mod must load and be useful with no other `rpg_*` mod installed (see [architecture](../../docs/architecture.md)).

## Optional integrations

rpg_reputation (prices), rpg_npcs (traders)

Every integration is optional: if the other mod is missing, this one falls back to documented defaults.

## Design

See [docs/design.md](../../docs/design.md), section "2. Quests".

## Layout (once built)

```
rpg_economy/
├── horizon-mod.toml   manifest (id = "rpg_economy", api = "0.2")
├── Cargo.toml         code mods only
├── src/               code mods only
├── data/rpg_economy/          data (items, recipes, loot, structures)
└── assets/rpg_economy/        models, textures, lang
```

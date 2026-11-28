# rpg_mastery: Weapon and tool mastery

> **Status:** planning. Nothing is implemented yet. Milestone **M2** in the [roadmap](../../docs/roadmap.md).

## What it is

Mastery per weapon family and tool type, gained from use and kills, raised further by mastery books. There is no XP and no player level.

## Works alone as

Mastery for vanilla weapons and tools.

This mod must load and be useful with no other `rpg_*` mod installed (see [architecture](../../docs/architecture.md)).

## Optional integrations

rpg_skills (unlocks skills), rpg_weapons

Every integration is optional: if the other mod is missing, this one falls back to documented defaults.

## Design

See [docs/design.md](../../docs/design.md), section "6. Mastery".

## Layout (once built)

```
rpg_mastery/
├── horizon-mod.toml   manifest (id = "rpg_mastery", api = "0.2")
├── Cargo.toml         code mods only
├── src/               code mods only
├── data/rpg_mastery/          data (items, recipes, loot, structures)
└── assets/rpg_mastery/        models, textures, lang
```

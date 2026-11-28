# rpg_dungeons: Dungeons

> **Status:** planning. Nothing is implemented yet. Milestone **M5** in the [roadmap](../../docs/roadmap.md).

## What it is

Underground, sky and hell dungeons, handcrafted and procedurally generated, boss lairs, and keys for the story-critical ones.

## Works alone as

Dungeons that spawn in vanilla worlds.

This mod must load and be useful with no other `rpg_*` mod installed (see [architecture](../../docs/architecture.md)).

## Optional integrations

rpg_mobs (inhabitants), rpg_loot (rewards), rpg_bosses (lairs), rpg_regions (strength)

Every integration is optional: if the other mod is missing, this one falls back to documented defaults.

## Design

See [docs/design.md](../../docs/design.md), section "8. Dungeons".

## Layout (once built)

```
rpg_dungeons/
├── horizon-mod.toml   manifest (id = "rpg_dungeons", api = "0.2")
├── Cargo.toml         code mods only
├── src/               code mods only
├── data/rpg_dungeons/          data (items, recipes, loot, structures)
└── assets/rpg_dungeons/        models, textures, lang
```

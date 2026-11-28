# rpg_loot: Loot scaling

> **Status:** planning. Nothing is implemented yet. Milestone **M3** in the [roadmap](../../docs/roadmap.md).

## What it is

Loot whose rarity and level follow the strength of its source (region, dungeon or mob), including rune and weapon drops.

## Works alone as

Scaled drops for vanilla chests and mobs.

This mod must load and be useful with no other `rpg_*` mod installed (see [architecture](../../docs/architecture.md)).

## Optional integrations

rpg_regions (source strength), rpg_runes (rune drops), rpg_weapons (weapon drops)

Every integration is optional: if the other mod is missing, this one falls back to documented defaults.

## Design

See [docs/design.md](../../docs/design.md), section "4. Runes, 3. Weapons".

## Layout (once built)

```
rpg_loot/
├── horizon-mod.toml   manifest (id = "rpg_loot", api = "0.2")
├── Cargo.toml         code mods only
├── src/               code mods only
├── data/rpg_loot/          data (items, recipes, loot, structures)
└── assets/rpg_loot/        models, textures, lang
```

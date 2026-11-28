# rpg_armor: Armour

> **Status:** planning. Nothing is implemented yet. Milestone **M1** in the [roadmap](../../docs/roadmap.md).

## What it is

Armour sets in the same six rarity tiers with fixed stats. Defence comes from armour and runes, because there is no player levelling.

## Works alone as

An armour pack for any server.

This mod must load and be useful with no other `rpg_*` mod installed (see [architecture](../../docs/architecture.md)).

## Optional integrations

rpg_runes (armour runes), rpg_fx (visuals)

Every integration is optional: if the other mod is missing, this one falls back to documented defaults.

## Design

See [docs/design.md](../../docs/design.md), section "3. Weapons, 4. Runes".

## Layout (once built)

```
rpg_armor/
├── horizon-mod.toml   manifest (id = "rpg_armor", api = "0.2")
├── Cargo.toml         code mods only
├── src/               code mods only
├── data/rpg_armor/          data (items, recipes, loot, structures)
└── assets/rpg_armor/        models, textures, lang
```

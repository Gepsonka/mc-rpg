# rpg_runes: Runes and rune table

> **Status:** planning. Nothing is implemented yet. Milestone **M1** in the [roadmap](../../docs/roadmap.md).

## What it is

Runes, the rune table block, rune slots that grow with rarity, engraving and removal, and elemental runes (earth, water, fire, blood, sun, void and more). Replaces vanilla enchantments.

## Works alone as

A rune system for any weapon or armour, including vanilla items.

This mod must load and be useful with no other `rpg_*` mod installed (see [architecture](../../docs/architecture.md)).

## Optional integrations

rpg_weapons and rpg_armor (slot counts by rarity), rpg_skills (elements change skills), rpg_fx (visuals), rpg_loot (drops)

Every integration is optional: if the other mod is missing, this one falls back to documented defaults.

## Design

See [docs/design.md](../../docs/design.md), section "4. Runes".

## Layout (once built)

```
rpg_runes/
├── horizon-mod.toml   manifest (id = "rpg_runes", api = "0.2")
├── Cargo.toml         code mods only
├── src/               code mods only
├── data/rpg_runes/          data (items, recipes, loot, structures)
└── assets/rpg_runes/        models, textures, lang
```

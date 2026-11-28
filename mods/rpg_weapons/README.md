# rpg_weapons: Weapons and rarity

> **Status:** planning. Nothing is implemented yet. Milestone **M1** in the [roadmap](../../docs/roadmap.md).

## What it is

All weapon families (sword, greatsword, axe, spear, bow, crossbow, staff, dagger, mace, shield, necromancer weapon, bard instrument), six rarity tiers from common (green) to mythic (gold), fixed stats. Found, crafted or dropped by bosses.

## Works alone as

A weapon pack for any server; works with vanilla enchantments and vanilla armour.

This mod must load and be useful with no other `rpg_*` mod installed (see [architecture](../../docs/architecture.md)).

## Optional integrations

rpg_runes (slot count by rarity), rpg_mastery (mastery gain), rpg_skills (skill sets per family), rpg_fx (visuals)

Every integration is optional: if the other mod is missing, this one falls back to documented defaults.

## Design

See [docs/design.md](../../docs/design.md), section "3. Weapons".

## Layout (once built)

```
rpg_weapons/
├── horizon-mod.toml   manifest (id = "rpg_weapons", api = "0.2")
├── Cargo.toml         code mods only
├── src/               code mods only
├── data/rpg_weapons/          data (items, recipes, loot, structures)
└── assets/rpg_weapons/        models, textures, lang
```

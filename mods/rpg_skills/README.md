# rpg_skills: Skills and hotkeys

> **Status:** planning. Nothing is implemented yet. Milestone **M2** in the [roadmap](../../docs/roadmap.md).

## What it is

A hotkey skill framework with icons, cooldowns and other resources. Other mods register skills with it.

## Works alone as

The framework plus a small skill set for vanilla weapons.

This mod must load and be useful with no other `rpg_*` mod installed (see [architecture](../../docs/architecture.md)).

## Optional integrations

rpg_mastery (unlock gating), rpg_runes (elements change skills), rpg_weapons (skill sets per family)

Every integration is optional: if the other mod is missing, this one falls back to documented defaults.

## Design

See [docs/design.md](../../docs/design.md), section "5. Skills".

## Layout (once built)

```
rpg_skills/
├── horizon-mod.toml   manifest (id = "rpg_skills", api = "0.2")
├── Cargo.toml         code mods only
├── src/               code mods only
├── data/rpg_skills/          data (items, recipes, loot, structures)
└── assets/rpg_skills/        models, textures, lang
```

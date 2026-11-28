# rpg_fx: Rune effects (3D)

> **Status:** planning. Nothing is implemented yet. Milestone **M2** in the [roadmap](../../docs/roadmap.md).

## What it is

Generated 3D effects on items built from combinable pieces: glowing blades, orbiting cubes, trails, particles and auras. Always visible and configurable.

## Works alone as

An effects library that applies effects to any item that carries effect data.

This mod must load and be useful with no other `rpg_*` mod installed (see [architecture](../../docs/architecture.md)).

## Optional integrations

rpg_runes (effect chosen from the rune set)

Every integration is optional: if the other mod is missing, this one falls back to documented defaults.

## Design

See [docs/design.md](../../docs/design.md), section "7. Rune visual effects".

## Layout (once built)

```
rpg_fx/
├── horizon-mod.toml   manifest (id = "rpg_fx", api = "0.2")
├── Cargo.toml         code mods only
├── src/               code mods only
├── data/rpg_fx/          data (items, recipes, loot, structures)
└── assets/rpg_fx/        models, textures, lang
```

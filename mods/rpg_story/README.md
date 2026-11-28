# rpg_story: Campaign and story

> **Status:** planning. Nothing is implemented yet. Milestone **M6** in the [roadmap](../../docs/roadmap.md).

## What it is

The corruption storyline: regional chains, the boss drop chain, lore books and cutscene-style moments. The one mod allowed to require the others.

## Works alone as

Needs the other mods; it is the campaign layer.

**Exception:** this is the campaign layer. It requires the other mods, which is the one place the standalone rule does not apply.

## Optional integrations

All other rpg_* mods

Every integration is optional: if the other mod is missing, this one falls back to documented defaults.

## Design

See [docs/design.md](../../docs/design.md), section "1. Storyline".

## Layout (once built)

```
rpg_story/
├── horizon-mod.toml   manifest (id = "rpg_story", api = "0.2")
├── Cargo.toml         code mods only
├── src/               code mods only
├── data/rpg_story/          data (items, recipes, loot, structures)
└── assets/rpg_story/        models, textures, lang
```

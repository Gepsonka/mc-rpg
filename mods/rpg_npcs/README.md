# rpg_npcs: NPCs

> **Status:** planning. Nothing is implemented yet. Milestone **M4** in the [roadmap](../../docs/roadmap.md).

## What it is

An NPC framework: models, dialogue, trade, daily schedules and interaction.

## Works alone as

An NPC library driven by dialogue files.

This mod must load and be useful with no other `rpg_*` mod installed (see [architecture](../../docs/architecture.md)).

## Optional integrations

rpg_quests (quest givers), rpg_economy (traders), rpg_reputation (reactions)

Every integration is optional: if the other mod is missing, this one falls back to documented defaults.

## Design

See [docs/design.md](../../docs/design.md), section "2. Quests, 11. Settlements".

## Layout (once built)

```
rpg_npcs/
├── horizon-mod.toml   manifest (id = "rpg_npcs", api = "0.2")
├── Cargo.toml         code mods only
├── src/               code mods only
├── data/rpg_npcs/          data (items, recipes, loot, structures)
└── assets/rpg_npcs/        models, textures, lang
```

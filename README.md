# Horizon RPG

A fantasy action-RPG overhaul for **[Horizon](https://playhorizon.dev)**, the Rust reimplementation of Minecraft: Java Edition 26.3. Its feel comes from *Valheim* and *Dragonwilds*: a lived-in world of towns, castles and dungeons, hunted by a spreading corruption, where your strength comes from the weapons you master and the runes you engrave, not from a character level.

> **Status: planning.** Nothing is developed yet. This repository holds the design, the architecture, the API feasibility research, the roadmap and an empty folder per mod. The first work is a set of API spikes (milestone M0).

## What makes it different

| Pillar | Summary |
|---|---|
| **Weapon mastery, not classes** | Use a weapon and you master it. No classes, no player level, no XP. |
| **Gear is power** | Strength comes from weapons, tools and armour, and from the runes engraved on them. |
| **Six rarity tiers** | Common (green) to mythic (gold). Fixed stats, no random rolls. |
| **Runes** | They replace vanilla enchantments, grow with rarity, can be removed. Elemental runes (earth, water, fire, blood, sun, void, …) change damage and skills. |
| **Rune effects** | Each rune combination gives a weapon its own 3D effect in Minecraft's blocky style. |
| **Hotkey skills** | Skills with blocky icons, unlocked by mastery. |
| **A full world** | Medieval-scale towns, city fortresses, castles (friendly and corrupted) joined by signposted roads; underground, sky and hell dungeons; new mobs and five opening bosses. |
| **Living NPCs** | Local reputation from hostile to overly friendly, Witcher-style side quests for gold, regional questlines, and a quest journal. |
| **You are a nobody** | A corruption story told through dialogue, lore, set pieces and the world itself. |

The full design, including every decision and every open question, is in [docs/design.md](docs/design.md).

## One standalone mod per subsystem

Every big subsystem is its own mod, and each works **alone**. Cooperation between them is optional and always degrades gracefully. Details and the rules every mod follows are in [docs/architecture.md](docs/architecture.md).

| Mod | Subsystem | Milestone |
|---|---|---|
| [`rpg_weapons`](mods/rpg_weapons) | Weapon families, six rarity tiers, fixed stats | M1 |
| [`rpg_runes`](mods/rpg_runes) | Runes, rune table, elements, slots | M1 |
| [`rpg_armor`](mods/rpg_armor) | Armour sets and armour runes | M1 |
| [`rpg_mastery`](mods/rpg_mastery) | Weapon and tool mastery, mastery books | M2 |
| [`rpg_skills`](mods/rpg_skills) | Hotkey skills, icons, cooldowns and resources | M2 |
| [`rpg_fx`](mods/rpg_fx) | Generated 3D rune effects | M2 |
| [`rpg_regions`](mods/rpg_regions) | Regions, distance scaling, corruption | M3 |
| [`rpg_loot`](mods/rpg_loot) | Strength-scaled loot | M3 |
| [`rpg_mobs`](mods/rpg_mobs) | New mobs with their own models and AI | M3 |
| [`rpg_npcs`](mods/rpg_npcs) | NPC framework, dialogue, schedules | M4 |
| [`rpg_economy`](mods/rpg_economy) | Gold and shops | M4 |
| [`rpg_reputation`](mods/rpg_reputation) | Local reputation and crime | M4 |
| [`rpg_quests`](mods/rpg_quests) | Quest engine, side quests, journal | M4 |
| [`rpg_settlements`](mods/rpg_settlements) | Villages, towns, castles, roads | M5 |
| [`rpg_dungeons`](mods/rpg_dungeons) | Underground, sky and hell dungeons | M5 |
| [`rpg_bosses`](mods/rpg_bosses) | Boss framework with phases and scaling | M6 |
| [`rpg_story`](mods/rpg_story) | The corruption campaign (requires the others) | M6 |

A modpack, `packs/horizon-rpg`, will install them all together.

## What Horizon allows (summary)

Research from 2026-11-28, completed by the eight M0 spikes: the short version, with the decisions waiting on the maintainer, is [docs/m0-summary.md](docs/m0-summary.md); the full per-subsystem table is in [docs/feasibility.md](docs/feasibility.md). Everything from the spikes is from a third-party snapshot of Horizon and not yet confirmed for the official API.

- **Confirmed:** content mods can add items (with rarity and models), blocks, recipes, loot tables and **structures with template pools**, so towns, castles and procedural dungeons are possible. Mods can depend on each other optionally.
- **Big risks, unverified:** per-item data (needed for runes), brand-new entity types with their own models and AI (needed for mobs and bosses), 3D effects and custom client UI (rune effects, skill icons, quest journal, rune table), and roads between settlements.
- The mod API is **experimental** (`api = "0.2"`), so expect breakage and pin a Horizon build.
- Java mods (Fabric, Forge, NeoForge) do not run on Horizon.

The M0 spikes exist to turn each "unverified" into a yes, a no or a fallback before any mod commits to a design.

## Roadmap

| Milestone | Goal |
|---|---|
| **M0** | Foundations and API spikes |
| **M1** | Gear core: weapons, runes, armour |
| **M2** | Combat progression: mastery, skills, effects |
| **M3** | World strength: regions, loot, mobs |
| **M4** | People: NPCs, economy, reputation, quests |
| **M5** | Places: settlements and dungeons |
| **M6** | Bosses and story |
| **M7** | Polish and release |

Detail: [docs/roadmap.md](docs/roadmap.md). Decisions taken so far: [docs/decisions.md](docs/decisions.md). Work is tracked in this repository's GitHub issues and milestones.

## Repository layout

```
docs/                 design, architecture, feasibility, roadmap, contracts, spikes
mods/<mod_id>/        one folder per standalone mod (README now; manifest and code later)
packs/horizon-rpg/    the modpack (later)
tools/                generators and helpers (later)
.claude/skills/orchestrate/   the agent orchestration skill (see below)
```

## How the work is done

Tickets are GitHub issues. A Claude Sonnet orchestrator dispatches them to headless **Muse Spark 1.3** coding agents in the pi harness (xhigh effort), each in its own git worktree, then reviews and tests the result with Sonnet reviewers and in the game before merging. See [.claude/skills/orchestrate/SKILL.md](.claude/skills/orchestrate/SKILL.md). Because each mod is standalone, tickets for different mods rarely touch the same files and can run in parallel.

## Getting started (once M0 is done)

Prerequisites: your own copy of Minecraft: Java Edition 26.3, the Horizon launcher with an instance, and Rust 1.95 or newer.

```powershell
cargo install --locked --git https://github.com/horizon-rust/horizon cargo-horizon-mod
```

Create or build a mod inside its folder under `mods/` with `cargo horizon-mod new | build | check`. Try a content mod without packaging by putting `--dev-mod "<path>"` in the launcher's *Game arguments*. Native mods are built by the launcher: `horizon-launcher native-build <mod folder> --instance "<name>" --trust-native-code`.

## References

- Horizon docs: [Mods and data packs](https://playhorizon.dev/docs/mods), [Make a mod](https://playhorizon.dev/docs/make-a-mod), [The manifest](https://playhorizon.dev/docs/mod-manifest), [Mod code](https://playhorizon.dev/docs/mod-code), [Content mods](https://playhorizon.dev/docs/content-mods), [APIs at a glance](https://playhorizon.dev/docs/apis), [FAQ](https://playhorizon.dev/docs/faq)

*Horizon is an unofficial fan project, not affiliated with Mojang Studios or Microsoft. This mod will be too.*

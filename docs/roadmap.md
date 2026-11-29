# Roadmap

Nothing is developed yet. The first job is to find out what the Horizon mod API allows, then build the mods in small standalone steps. Every milestone is a GitHub milestone, every mod has an epic issue, and tickets are created for a milestone when the previous one has answered its open questions.

Order rule: build what other mods lean on first, and keep each mod usable alone at the end of its milestone.

| Milestone | Goal | Mods |
|---|---|---|
| **M0: Foundations and API spikes** | Know what Horizon allows. Repo tooling, a hello-world mod, and findings in `docs/spikes/` | none (spikes only) |
| **M1: Gear core** | Weapons with six tiers, runes and the rune table, armour | `rpg_weapons`, `rpg_runes`, `rpg_armor` |
| **M2: Combat progression** | Mastery, hotkey skills, rune visual effects | `rpg_mastery`, `rpg_skills`, `rpg_fx` |
| **M3: World strength** | Regions with distance scaling, scaled loot. Corruption waits for its design task; `rpg_mobs` is **blocked** until upstream has a complete mob mod system (decision 1) | `rpg_regions`, `rpg_loot` (`rpg_mobs` blocked) |
| **M4: People** | NPCs, gold and shops, reputation, quests and journal | `rpg_npcs`, `rpg_economy`, `rpg_reputation`, `rpg_quests` |
| **M5: Places** | Villages, towns, castles, roads, dungeons | `rpg_settlements`, `rpg_dungeons` |
| **M6: Bosses and story** | Boss framework, the five opening bosses, the campaign. `rpg_bosses` is **blocked** with `rpg_mobs` (decision 1); `rpg_story` can start with quests and dialogue and gains bosses later | `rpg_bosses` (blocked), `rpg_story` |
| **M7: Polish and release** | Balance, performance, the modpack, registry submission | all, `packs/horizon-rpg` |

## M0: spikes

Each spike ends with a findings document in `docs/spikes/` and an update of [feasibility.md](feasibility.md). No feature code.

1. **Tooling and shared code:** install `cargo-horizon-mod`, set up an instance, build a hello-world content mod and a code mod, run them, and decide how mods share code (the `.hmod` packs only its own source).
2. **Per-item data:** can an item stack carry custom data (slots, runes), persisted and synced to the client? Decides the rune design.
3. **Custom entities:** can a code mod register entity types with their own models, AI and attributes? Decides `rpg_mobs`, `rpg_bosses`, `rpg_npcs`.
4. **Client rendering and effects:** held-item drawing, custom particles, effects on models, the shader state. Decides `rpg_fx`.
5. **Client UI and input:** hotkeys, custom HUD and skill icons, custom screens (rune table, journal, dialogue), client-to-server messages. Decides `rpg_skills`, `rpg_quests`, `rpg_runes`.
6. **World generation:** structure sets, template pools, spacing, biomes, sky and Nether placement, roads between settlements. Decides `rpg_settlements`, `rpg_dungeons`, `rpg_regions`.
7. **Combat and game hooks:** damage and attack hooks, blocking vanilla enchanting, summoning, boss bars, per-player attachments, multiplayer behaviour.
8. **Cross-mod calls:** optional dependencies in practice, mod-to-mod calls, and the contract style in `docs/architecture.md`.

**M1 tickets:** thirteen implementation tickets are written (issues #37 to #49: `rpg_weapons` #37-#41, `rpg_runes` #42-#46, `rpg_armor` #47-#49). They carry the label `blocked: tooling` and are held until a mod can be built and loaded; the orchestrator does not dispatch `blocked: *` tickets.

**M0 status:** all eight spikes are merged. Their results and the decisions waiting on the maintainer are in [m0-summary.md](m0-summary.md).

## Later milestones

Each mod gets an epic issue now. Its detailed tickets are written when its milestone starts, using what the spikes found. The design for every mod is in [design.md](design.md).

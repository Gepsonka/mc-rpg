# Decisions log

Decisions taken by the maintainer, newest first. The reasoning behind each is in the linked document. A decision can be reopened; say so and it is logged here.

## 2026-11-29: after the M0 spikes

The eight M0 spikes (see [m0-summary.md](m0-summary.md)) showed what the Horizon mod API allows, from a third-party snapshot that is not confirmed for the official API. The maintainer decided:

| # | Topic | Decision | Consequence |
|---|---|---|---|
| 1 | Mobs | **No re-skinned vanilla mobs. Wait for a complete mob mod system** (new entity types with their own models and AI). | `rpg_mobs` and `rpg_bosses` are blocked on upstream entity support and are not started. Their epics (#17, #24) carry `blocked: api`. Design section 9 stays as written. Milestones M3 and M6 are re-ordered around this (see [roadmap.md](roadmap.md)). Vanilla-villager NPCs with chest-menu dialogue (`rpg_npcs`) are not covered by this decision and stay possible. |
| 2 | Tag namespace | Go with the recommendation: **decide after server-side tag reading is verified on the official API.** Until then each mod declares rarity and element in its own data and exposes a query. | `docs/architecture.md` no longer fixes `rpg:` tag ids. `docs/contracts.md` stays a draft. |
| 3 | Roads | **Accept runtime-built roads** (paved lazily near players, loaded chunks only). | Design section 11 is satisfied that way; no road generator at world-generation time. |
| 4 | Corruption | **Needs more design.** The block-level proposal (stored per-chunk tags, no biome conversion) is **not** accepted yet. | Open design task: issue "Design: the corruption system". `rpg_regions` corruption work waits for it; region strength by distance can proceed. |
| 5 | Effect settings | Accept **temporarily**: a global server setting plus vanilla's Particles slider; no trails or first-person orbits; capped number of unique rune effects. | Revisit when per-player effect APIs or world-space client drawing exist. |
| 6 | Gear scope | Accept: melee families get full fixed stats; ranged, necromancer and bard weapons ship with vanilla handling plus code-side effects until upstream hooks exist; armour runes act on funnelled typed damage only; boss scaling is health only. | Shapes the M1 tickets. |
| 7 | Experimental level | Accept: pin a Horizon build for M1 and M2; the rune table and quest journal start as chest menus; custom screens come later. | |
| 8 | Code mod mode | Accept: WebAssembly wherever the API allows, native only where needed. | A native mod needs a source security review and player trust. |

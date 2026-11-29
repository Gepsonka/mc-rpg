# `06-worldgen/` — spike 06 examples (not built, not checked)

Provenance: shapes follow vanilla Minecraft: Java Edition 26.3 data
formats plus the field names the fork snapshot's decoder accepts
(`crates/horizon-world/src/worldgen/structure/`: `start.rs`,
`jigsaw.rs`, `height_provider.rs`; `docs/mods.md` "Content mods
(API 0.2)"). They were **not** validated by `cargo horizon-mod check`
(the tool is uninstallable while `github.com/horizon-rust/horizon`
returns 404). Do not copy into `mods/` without re-checking.
`region_strength.rs` uses no mod API and is not compiled against the
official API.

| File | What it shows | Spike question |
|---|---|---|
| `structure_example.json` | A `minecraft:jigsaw` structure with a fixed absolute start of Y 180 (no heightmap projection), `beard_thin` adaptation, dimension padding | Q1, Q3 |
| `structure_set_example.json` | Its structure set: `random_spread` spacing 34 / separation 8 / salt | Q1 |
| `template_pool_example.json` | A room pool with weighted gate/cells/lair elements for procedural assembly (pool name comes from the file path; vanilla pools take only `fallback` + `elements`) | Q2 |
| `biome_tag_example.json` | A vanilla biome tag gating placement (no custom biomes — Q5) | Q1, Q5 |
| `region_strength.rs` | Pure strength-from-distance function + 6 unit tests (`rustc --test`, all pass). `BAND_WIDTH` 512 and `MAX_STRENGTH` 5 are placeholders the maintainer has not chosen | Q6 |

Missing pieces the sketches point at but do not include: the structure
templates `rpg_dungeons:sky/room_gate`, `rpg_dungeons:sky/room_cells`
and `rpg_dungeons:sky/room_lair`, the start pool
`rpg_dungeons:sky_dungeon/entrance`, and the biome tag
`rpg_dungeons:has_sky_dungeon` referenced by `structure_example.json`.

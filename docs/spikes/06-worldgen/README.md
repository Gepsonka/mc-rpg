# `06-worldgen/` — spike 06 examples (not built, not checked)

Provenance: shapes follow vanilla Minecraft: Java Edition 26.3 data
formats plus the field names the fork snapshot's decoder accepts
(`crates/horizon-world/src/worldgen/structure/`: `start.rs`,
`jigsaw.rs`, `height_provider.rs`; `docs/mods.md` "Content mods
(API 0.2)"). They were **not** validated by `cargo horizon-mod check`
(the tool is uninstallable while `github.com/horizon-rust/horizon`
returns 404). Do not copy into `mods/` without re-checking.

| File | What it shows | Spike question |
|---|---|---|
| `structure_example.json` | A `minecraft:jigsaw` structure starting at absolute Y 180 (sky), `beard_thin` adaptation, dimension padding | Q1, Q3 |
| `structure_set_example.json` | Its structure set: `random_spread` spacing 34 / separation 8 / salt | Q1 |
| `template_pool_example.json` | A room pool with weighted gate/cells/lair elements for procedural assembly | Q2 |
| `biome_tag_example.json` | A vanilla biome tag gating placement (no custom biomes — Q5) | Q1, Q5 |
| `region_strength.rs` | Pure strength-from-distance function + 6 unit tests (`rustc --test`, all pass) | Q6 |

# Two-mod sketch: region strength query (UNBUILT, UNCHECKED)

Two toy mods showing how `rpg_loot` would ask `rpg_regions` for the
strength at a position. Unbuilt and unchecked: written against the
message-bus shape read in the fork snapshot (WIT `horizon:mods@0.1.0`,
capability `inter-mod`), which is NOT the official `api = "0.2"` surface.
The manifests and tag files below use only keys the official format
accepts; the Rust file is pseudocode against the fork API and is
labelled as such in its first line.

- `strength_provider/horizon-mod.toml` — the `rpg_regions` stand-in.
  Exposes a strength value; answers requests on its channel.
- `strength_consumer/horizon-mod.toml` — the `rpg_loot` stand-in.
  Declares the provider `[dependencies]` entry `optional = true`, so it
  loads alone and uses the default strength when the provider is absent.
- `rarity_mythic.json` — vanilla item-tag format for the shared tag
  `c:rarity_mythic` (file path `data/c/tags/item/rarity_mythic.json`).
  Any weapon or armour mod adds its items to the shared `c:rarity_*`
  tags; the reader tolerates a missing tag (partner absent) or missing
  entries.
- `message.rs` — the byte codec both sides share. Messages are untrusted
  bytes: every field is range-checked, short messages are ignored, and a
  timed-out request falls back to the default strength.

Byte format `rpg_regions/strength/request` (8 bytes, little-endian):
`x: i32`, `z: i32`. Answer `rpg_regions/strength/answer` (2 bytes):
`strength: u16` in 0..=100, `tier: u8` reserved, `flags: u8` reserved.
Anything else is ignored.

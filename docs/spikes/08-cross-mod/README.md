# Two-mod sketch: region strength query (UNBUILT, UNCHECKED)

Two toy mods showing how `rpg_loot` would ask `rpg_regions` for the
strength at a position. Unbuilt and unchecked: written against the
message-bus shape read in the fork snapshot (WIT `horizon:mods@0.1.0`,
capability `inter-mod`), which is NOT the official `api = "0.2"` surface.
Nothing here is a call the official API can make today; it is a sketch of
what the official equivalent would need.

- `strength_provider/horizon-mod.toml` — the `rpg_regions` stand-in
  (official-format keys only). `strength_provider.rs` is its
  pseudocode: it exposes the named API, subscribes to the request
  channel, and answers each request with a directed reply.
- `strength_consumer/horizon-mod.toml` — the `rpg_loot` stand-in
  (official-format keys only, provider entry `optional = true`, so it
  loads alone). `strength_consumer.rs` is its pseudocode: it probes the
  named API at startup and on a timer, sends directed requests, matches
  answers on `req_id`, and falls back to the default strength.
- The fork-shaped manifest delta (api "0.3", the `inter-mod` capability,
  `provides`) is described in words in each `.rs` file, not written as
  TOML: TOML sketches keep official-format keys only.
- `message.rs` — the byte codec both sides share. Requests carry
  `req_id, x, z` (12 bytes); answers echo them plus `strength` (14
  bytes), so a consumer with several outstanding requests matches each
  answer, and foreign or late answers are ignored. Messages are untrusted
  bytes: every field is range-checked, short or wild messages are
  ignored, and a timed-out request falls back to the default strength.
- `rarity_mythic.json` — vanilla item-tag format for the shared tag
  `c:rarity_mythic` (file path `data/c/tags/item/rarity_mythic.json`).
  Each weapon or armour mod ships its own copy of the tag file; the game
  merges the copies. The reader tolerates a missing tag (partner absent)
  or missing entries. Never use `"replace": true` on a shared tag.

# 04-client-fx sketches (unbuilt, unchecked)

Two hand-written sketches for spike 04, not part of any mod:

- `rune_blade.json` — a content item-model definition
  (`assets/<id>/items/*.json` shape): one `minecraft:select` on
  `minecraft:custom_model_data` mapping rune names to blade models,
  with a fallback. The resolver reads `custom_model_data` as a strings
  list (the float-driven form is `range_dispatch` with thresholds).
- `rune_blade.declaration.json` — the matching content-mod item
  declaration (`data/<id>/horizon/item/*.json` shape): only the keys
  the format accepts (`template`, `max_stack_size`, `rarity`).

Both are unchecked against `cargo horizon-mod check` and against the
official 0.2 API. In particular, no read has shown which API (if any)
writes the driving `custom_model_data` value onto a modded stack —
see `../04-client-fx.md` Q5 and the test plan.

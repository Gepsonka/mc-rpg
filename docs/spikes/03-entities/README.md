# Spike 03 examples (sketches, not run)

These files illustrate the findings in `../03-entities.md`. They are
**sketches, not working code**: nothing here was built or checked. The
fork snapshot was only read, never built or run, and the
official toolchain is uninstallable while `horizon-rust/horizon` returns
404, so there is no SDK to compile against and no game to test in.

- `sentinel-sketch.rs` — the mod-mob loop (spawn, per-tick mending and
  steering notes, player-blow scaling, right-click interaction) in the
  fork's server-mod shape (`horizon:mods@0.1.0`, capability `entities`),
  with fork citations in its comments. Shows what
  answers Q3 (AI/attributes), Q4 (summoning), Q5 (vanilla-visible sync)
  and Q6 (NPC interaction) in the fork. Not compilable here; the official
  0.2 shape (`mod_api::Hooks` + Parts) differs. Health 40.0 is the sketch
  author's own number (the fork's example and its test use 20 health; the
  divisor default of 3.0 is the fork's own).
- `wisp-lantern.json` — a content-mod item in the documented 0.2 format
  (vanilla template + rarity, cf. the official "Content mods" page). This
  is the kind of item an `item_display` riding an invisible mob would show
  as the visible, custom-textured body of a "new" mob (the Q2 fallback).
  Unchecked: `cargo-horizon-mod check` could not be run.

Nothing here goes under `mods/`. Once the toolchain is unblocked, the
next step is: install the tool, open the SDK rustdoc, and rewrite the
sketch against the real `horizon-mod-api`.

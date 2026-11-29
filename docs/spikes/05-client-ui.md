# Spike 05: Client UI and input — hotkeys, HUD, screens, messages

Date: 2026-11-29. Sketches (unbuilt, unchecked): `05-client-ui/`.

## Sources and provenance

Each question below carries an `Official docs:` line and a `Fork:` line.

- `Official docs:` — playhorizon.dev (API 0.2), fetched with curl for
  comparison. The "Mod code" page (`/docs/mod-code`) describes a code
  mod as one Rust crate whose root implements `mod_api::Hooks`, offers
  `cargo horizon-mod hooks <text>` for offline hook search, and asks
  for `mod API:` issues for anything missing. Its capability table
  lists "Draw, play sounds, read keys" and "Let players change options"
  as things a code mod can do, but both link to modding-book pages on
  `github.com/horizon-rust/horizon`, which returns HTTP 404 (checked
  2026-11-29; the GitHub API record for the repo 404s
  the same way). So the official side names the area; the detail is
  not reachable there.
- `Fork:` — a third-party snapshot of Horizon (commit b98aa12,
  2026-10-29, API `horizon:mods@0.1.0`): the WIT package
  `crates/horizon-mod-sdk/wit/horizon.wit`, the generated reference
  `docs/api/mods-reference.md`, the guides `docs/api/mods.md` and
  `docs/mods.md`, the SDK examples in
  `crates/horizon-mod-sdk/examples/` and the example mods in
  `mods/official/`. The snapshot was read, not run; nothing from it
  was executed. All fork paths are relative to the snapshot root, with
  `path:line` citations quoting at most a few short lines.

A fork-only finding is at best Likely in the body below: present in the
snapshot, not confirmed against the official 0.2 API. Headings use
exactly one of Yes / No / Partly / Could not verify; the summary table
repeats those words. Where the fork and the official docs disagree,
that is stated.

## Summary

| # | Question | Verdict |
|---|---|---|
| 1 | Hotkeys: registration, reading, rebinding | Partly |
| 2 | Custom HUD: skill bar, icons, cooldowns, resources | Partly |
| 3 | Custom screens vs vanilla container menus | Could not verify |
| 4 | Client↔server messages | Could not verify |
| 5 | Server-side re-validation | Could not verify |
| 6 | Fallbacks (book, container menus, chat) | Partly |

### 1. Partly — How are hotkeys registered and read (client side)? Can they be rebound by the player?

Official docs: name "read keys" only in a table row ("Draw, play sounds,
read keys" on `/docs/mod-code`); the detail lives in the unreachable
book, so rebinding and limits are not checkable on the official side.

Fork: `docs/api/mods-reference.md:407` (`## input`) with
`register-key` at `:452` and `key-down` at `:436`;
`crates/horizon-mod-sdk/wit/horizon.wit:253`;
`docs/mods.md:93` (the `input` capability row, including rebinding);
`mods/official/zoom/src/lib.rs:82`;
`mods/official/recipes/src/lib.rs:334`.

- Registration: `input::register_key(name, label, key)` — e.g.
  `input::register_key("zoom", "Zoom key", "key.keyboard.z")`
  (`mods/official/zoom/src/lib.rs:82`). Up to 16 keys per mod; an
  unknown key string is an error. The manifest needs
  `experimental = ["input"]`.
- Reading: events wait for `input::poll()` (at most 256 kept) and arrive
  as `key-down` / `key-up` carrying the mod's `name`, plus `use-start`
  / `use-stop` (with ticks held) for the use button on claimed items and
  `wheel` steps. `input::mapping(name)` reports a movement/click
  mapping's key label and held state (`key.forward`, `key.jump`, …);
  `input::clicks-per-second()` reports attack/use clicks in the last
  second.
- Rebinding: the game lists each registered key first as Key Binds rows
  on the mod's page in Options > Mods (click, press a key or mouse
  button; Esc binds none) — even for a mod without `ui`. The player's
  choice is kept in `horizon-mods.txt`
  (`key.<mod>.<name>:key.keyboard.z`) and wins over the default
  (`docs/mods.md:93`).
- Limits that shape skill design: keys are heard only while playing (no
  screen open) — a screen opening lets every held key up; the game's own
  mapping on the same key still runs (a mod's keys never suppress
  vanilla input — the one input a mod takes from the game is the wheel
  via `claim-wheel`, which stops the hotbar moving, and the use button
  on items named in `claim-items`, where the game then does nothing else
  with the click). A skill hotkey must therefore default to a key
  vanilla does not already spend, or live on a claimed item's use key.
  On fork evidence this rebindable-key design is Likely to carry over,
  but that is unconfirmed.

Fallback: default bindings on free keys plus chat-command aliases (the
official docs mention a command hook generically — "a tick, a command,
a block broken" — and the fork documents the `command` hook);
settings-page buttons can toggle modes.

Sketch: `05-client-ui/skill-hotkeys/`.

### 2. Partly — Can a mod draw a custom HUD (skill bar with icons, cooldowns, resource bars)?

Official docs: name "Draw ..." only in the same table row as Q1; no HUD
detail is reachable on the official side.

Fork: `docs/api/mods-reference.md:276` (`## hud`) and `:459`
(`## render`), `set-hud` at `:583`;
`crates/horizon-mod-sdk/wit/horizon.wit:78` (`interface hud`) and `:282`
(`interface render`); `docs/mods.md:92` (the `render` capability row)
and `:186` (budgets: 1 ms per tick, 0.1 ms per frame);
`mods/official/keystrokes/src/lib.rs:131` (`set_corner` in the frame
hook, redrawn only when its `View` changes at `:88`).

- Simple tier: `hud::set_panel(corner, lines)` — one panel of up to 16
  text lines (plain text, 256 characters, `0xRRGGBB`) per corner, drawn
  every frame until changed or cleared.
- Full tier (experimental, `experimental = ["render"]`):
  `render::set_hud(shapes)` — up to 1024 shapes drawn every frame over
  the HUD (after the hotbar, under chat and screens), hidden with the
  HUD (F1), until replaced: `fill` (coloured rectangles — cooldown and
  resource bars), `quad`, `sprite` (the game's own GUI sprites), `item`
  (an item's icon — skill icons), `text` (HUD font, optional shadow).
  `render::set_corner` places a `w × h` box in a corner, stacked with
  the game's overlays and other mods' panels; `render::gui_size()` and
  `render::text_width()` support layout.
- A skill bar is therefore: one `item` shape per skill icon plus one
  `fill` shape per cooldown/resource bar, refreshed from the `frame`
  hook with client-side timers; authoritative numbers (cooldown ends,
  resource values) arrive over `network` messages (Q4) and the client
  interpolates between them. The game's own HUD renderer draws
  everything — a mod never supplies shader code. The `frame` hook
  budget is 0.1 ms, so redraws happen only on change, as the keystrokes
  overlay does. On fork evidence this HUD design is Likely to carry
  over, but that is unconfirmed.

Icon art: `docs/design.md` §5 (decided) wants skill icons in the
Minecraft art style, in the project's own style. The `item` shape draws
only registered items, so custom icons need one content item per skill
(with its own texture and model); a `sprite` shape takes `gui/sprites/`
names that could come from resource-pack sprites. Neither route was
checked against the official 0.2 content format — Could not verify —
and belongs with spike 02 (item data), which owns template details.

Fallback: the `hud` text panel (skill names plus seconds as text) if
`render` shapes are ever unavailable; chat lines for rare events.

Sketch: `05-client-ui/skill-bar/`.

### 3. Could not verify — Can a mod open a custom screen (rune table, journal, dialogue, shop)? Or only vanilla container menus?

Official docs: silent — the `/docs/mod-code` capability table read for
this spike has no screens or menus row, and the detail would live in
the unreachable book.

Fork: `docs/api/mods-reference.md:326` (`## ui`) with `open-screen`
at `:391`, and `## ui-events` at `:395`;
`crates/horizon-mod-sdk/wit/horizon.wit:128` (`interface ui`) with
`open-screen` at `:187`; `docs/mods.md:907` (server menus), `:926`
(single-player menu limit), `:1203` ("Network and screens"), `:1249`
(single-player client-half limit);
`crates/horizon-mod-sdk/examples/cells-ui/src/lib.rs:93`
(`network_received` opens the screen) and `:117` (`ui_select` sends
back).

- Custom screens: within fixed widgets (experimental,
  `experimental = ["ui"]`). `ui::open_screen(screen)` shows the mod's
  screen — a title plus up to 64 widgets stacked down the middle (the
  game adds Done; Esc leaves). Widgets: `text` (one line, 256
  characters, colour), `button` (a press is
  `ui-events::select(id, 0)`; mods cycle labels for choices, e.g.
  "Corner: Top Left"), `item` (an item's icon and a name beside it),
  `list` (rows the player picks one of — a pick is
  `select(id, row)`). `ui::set_settings` fills the mod's page in
  Options > Mods; opening that page fires `settings-opened`. A second
  `open-screen` while open replaces the screen, so server updates
  re-render it.
- Listed in the snapshot's own "Not yet" list
  (`docs/mods.md:1249`): screens beyond these widgets — no free
  layout, no textures, no sliders, no text input (so no search box, no
  naming, no typed dialogue replies); no way to tell whether a
  player's client runs the mod's client half (a screen opened for one
  without it just does not show).
- Single-player limits (`docs/mods.md:926`, `:1249`): server `menus`
  for the window's own player in in-frame single player, and the
  client half running in in-frame single player (the server mod and
  its client half would share an id in one game), are both "not yet".
- Vanilla container menus: server-side (experimental,
  `experimental = ["menus"]`, manifest `api = "0.3"`).
  `menus::open` shows a 1–6-row chest menu
  (`minecraft:generic_9x<rows>`) with the mod's items; clicks reach
  `menu-events::clicked`; the player cannot take the items.
  `open-inventory` binds slots to a block entity's inventory
  (`storage`/`input`/`output` modes; shift-click moves stacks). Every
  client shows them, vanilla's too. The `cells` example's `/cellgui`
  is the same cell state as `/cellui` through a chest menu instead of
  the custom screen — the rune-table/shop fallback pattern,
  demonstrated in-tree.
- Mapping to our needs: rune table = `ui` screen with item rows plus
  buttons, or chest menu with named items; journal = `ui` screen with
  a `list` of entries plus `text` pages; dialogue = `ui` text plus
  buttons, or chat; shop = chest menu (`open-inventory` for buy/sell
  slots).

Fallbacks: vanilla container menus for the rune table and shops; chat
lines for dialogue; the `cells` `/cellgui` pattern is the template to
copy. The journal also degrades to chat pages.

Sketch: `05-client-ui/rune-table-screen/` (client half) and
`05-client-ui/rune-table-server/` (server half).

### 4. Could not verify — How do the client and server exchange messages (skill use, UI actions)? Is there a networking API?

Official docs: silent — no channel or message row in the capability
table read, and the detail would live in the unreachable book/SDK.

Fork: `docs/api/mods-reference.md:1330` (`## network`) with
`send-to` at `:1338`;
`crates/horizon-mod-sdk/wit/horizon.wit:1389` (`interface network`);
`docs/mods.md:1203` ("Network and screens" — the whole shape below);
`crates/horizon-mod-sdk/examples/cells-ui/tests/screen.toml` (test
script with `net`, `select`, `expect.net`, `expect.screen` steps).

- Shape: one mod, two halves sharing an id — a server mod
  (`side = "server"`, `api = "0.3"`) and a client mod
  (`side = "client"`); turning the id on in Options > Mods turns on
  both, each running where it belongs. Messages are bytes on a channel
  of the mod's own naming (`cell/state`, `[a-z0-9_./-]` up to 64
  characters, up to 30,000 bytes); the format is the mod's business.
  They travel as one custom payload channel in the play state,
  announced by the server in configuration — needing nothing from a
  vanilla client — and work in single player (the window is a client
  of its own server), on LAN and on dedicated servers. Single-player
  modes differ: this covers single player running its own server (the
  window as a client of it); the in-frame server-thread single player
  lacks the client half (`docs/mods.md:1249`, see Q3).
- Server→client: `network::send_to(player, channel, bytes)`, heard as
  `network_received(channel, bytes)`. Client→server:
  `network::send(channel, bytes)`, heard as
  `client_message(player, channel, bytes)` at the end of the server's
  tick. Limits: 64 messages / 256 KiB per call; a player sends at most
  32 messages a tick (more are dropped); sends to or from vanilla
  servers/clients are refused or silently not sent.
- Skill use would therefore be: hotkey event → client sends
  `skills/use` (`<skill-id>`) → server validates (Q5) → server sends
  state back (`skills/state`: cooldowns, resources) → HUD re-renders
  (Q2). UI actions: button press → `ui_select` → `network::send` →
  server decides → answers with new state → client re-opens the
  screen.

### 5. Could not verify — Where must the server re-validate (every skill use, every engraving)?

Official docs: silent — no validation rule is stated on the pages read.

Fork: `docs/mods.md:1227` ("**The server must not trust what a client
sends**: keep what the server showed each player on the server (the
`cells` example remembers which cell it opened for them, and ignores
any position in a message) and **check every request**"); the same
rule for mod-to-mod messages at `docs/mods.md:1411` ("check every
message, as the server must what a client sends"); the mechanism in
`crates/horizon-mod-sdk/examples/cells/src/lib.rs:1338`
(`client_message` matches the channel, then works only from
`self.screens` — server-kept state — and answers with
`network::send_to`).

Answer adopted as project policy regardless of API shape: every skill
use and every engraving/removal request is re-validated on the
server — cooldown ready, resource sufficient, skill actually unlocked
(mastery), engraving preconditions (near the table, owns the item,
slot count by rarity) — and the resulting numbers are recomputed
server-side. Client HUD and screens stay display-only; a client
message is a request, never a fact. The heading verdict is Could not
verify because the rule and the mechanism are fork-only; the policy
stands on its own.

Sketch: `05-client-ui/rune-table-server/` shows the checks.

### 6. Partly — Fallbacks: written book for the journal, vanilla container menus for the rune table and shops, chat for dialogue.

Official docs: the `/docs/mod-code` page mentions a command hook only
generically ("a tick, a command, a block broken"); book and menu
detail is not on the pages read. The official content-mods page
(`/docs/content-mods`) names exactly `template`, `max_stack_size`
(1–99) and `rarity` for an item entry, with `capabilities =
["registries"]` as the manifest value — no page slot.

Fork: `crates/horizon-mod-sdk/wit/horizon.wit:71` (`interface chat`,
local-only system lines after the mod's name); `docs/mods.md:907`
(server chest menus); nothing in the snapshot gives mods written
books.

| Need | Fallback | Verdict |
|---|---|---|
| Journal (screen) | `ui` list/text screen fed by `network` | Could not verify (fork-only, Q3) |
| Journal (book) | Written-book content item | Could not verify — an official item entry carries only `template`, `rarity`, `max_stack_size`, so a content item cannot carry pages; the snapshot never mentions written books for mods; the only route would be the `components` string in `menus`/`items` stacks, which this spike did not examine (belongs with spike 02, item data) |
| Rune table, shops | Server chest `menus`, shown to every client including vanilla (`/cellgui` pattern) | Could not verify (fork-only, Q3) |
| Dialogue | Chat lines (`chat`, server `players` messaging) plus menu/screen buttons for choices | Could not verify (fork-only) |
| Skill activation without hotkeys | Chat commands (`/skill <id>`); official docs mention a command hook generically, fork evidence documents it | Partly |

## Conflicts with `docs/design.md` and decisions for the maintainer

1. Everything in this spike is experimental in the snapshot:
   `docs/mods.md:389-391` (an experimental capability may change in
   any release and must also be named in `experimental`), and the
   official side marks code mods' hooks experimental too (`/docs/apis`
   stability table). The design assumes hotkeys, HUD bars and custom
   screens as solid ground; they are not — pin a build and expect
   breakage. Decision: accept the experimental level for M1–M2, or cut
   custom screens to the chest-menu fallback from the start.
2. HUD, hotkeys and custom screens exist only for players who run the
   client mod. A screen opened for a client without the half just does
   not show, and the server cannot detect that (`docs/mods.md:1249`);
   the client half in in-frame single player is likewise "not yet"
   (`:1249`), as are server menus for the window's own player in
   in-frame single player (`:926`). `docs/design.md` never says who
   sees what; custom registries (blocks, items) are not synced to
   vanilla clients, and client mods only work for players who run
   them. Decision: state per feature who sees what (Horizon client
   with the mod / any Horizon client / vanilla client).
3. One feature is two files: the server half is a separate mod at api
   0.3 and the client half at api 0.1 (`docs/mods.md:1203`), each with
   its own manifest but one shared id. `docs/feasibility.md:24`
   already requires players to run the same both-sides code mods as
   the server. Decision: keep the standalone rule per feature (one
   id, two halves, documented fallback when the client half is
   absent), never split halves across `rpg_*` mods.
4. The rune table block is invisible to vanilla clients
   (`docs/mods.md:1356-1360`: "A vanilla client does not see a server
   mod's blocks (registry sync is not built...)"), although chest
   menus show for them. Decision: if the rune table must work for
   vanilla clients, the table interaction needs the chest-menu path
   and the block needs a vanilla-acceptable stand-in; otherwise the
   table requires the client mod.
5. `docs/design.md` §5 leaves "hotbar-like bar or radial" open. The
   fork's `quad` shape (any four-cornered shape —
   `docs/api/mods-reference.md:503`) could draw a radial menu, and
   `claim-wheel` (`docs/api/mods-reference.md:455`, `claim-wheel` row) could drive its selection. Decision: bar first (simpler,
   matches the sketch), radial later — or the reverse; the spike
   supports either.

## Test plan for when the official SDK is reachable

Each item has numbered steps, an expected result, and a pass/fail
threshold. None of this has been run.

1. `cargo horizon-mod hooks key` in a fresh mod folder. Expect rows
   naming key registration and key-down/up events. Pass: at least one
   key-registration hook named; fail: empty output.
2. `cargo horizon-mod hooks hud`. Expect HUD panel/shape hooks with
   stated limits. Pass: a HUD hook with a documented shape limit;
   fail: none.
3. `cargo horizon-mod hooks screen`. Expect screen/menu hooks.
   Pass: a screen hook plus a container-menu hook; fail: neither.
4. `cargo horizon-mod hooks network`. Expect a client↔server channel.
   Pass: send/receive hooks on both halves; fail: one side missing.
5. Read the `horizon-mod-api` rustdoc under `.horizon/sdk/` for
   `input`, `ui`, `render`, `network`, `menus`. Pass per interface:
   present with the snapshot's names; fail per interface: absent or
   renamed (file a `mod API:` issue, see below).
6. Port the `05-client-ui` sketches to the official SDK and
   `cargo horizon-mod check` them. Pass: check clean; fail: check
   errors (record which names changed).
7. Hotkey round-trip: register a key, press it in-game, read the
   event. Pass: `key-down`/`key-up` each exactly once per press;
   fail: missing, doubled, or also firing with a screen open.
8. Rebind: change the key in Options > Mods, restart, press the new
   key. Pass: the new binding fires and `horizon-mods.txt` holds a
   `key.<mod>.<name>` entry that wins; fail: default still fires.
9. Per-frame HUD cost: set 1024 HUD shapes, then read the runtime's
   per-mod average call time (`Entry::cost`, shown on the Mods page
   per `docs/mods.md:186-192`) sampled over 600 frames. Pass: mean
   `frame` cost at or under the 0.1 ms budget; fail: over budget
   (cut shape count or redraw on change only).
10. Vanilla-client menu: open a chest menu for a vanilla client.
    Pass: the menu shows and clicks reach the server; pass (expected
    negative): no custom screen appears. Fail: menu absent or click
    lost.
11. Forged skill use: send a `skills/use` message for a skill on
    cooldown / a locked skill via the `net` step of a
    `cargo horizon-mod test` script (the harness's message-injection
    step, as in the `cells-ui` `tests/screen.toml`; whether the
    harness offers the same step for the server half is still open —
    else a scratch client build sending raw channel bytes). Pass:
    server rejects with no effect; fail: any effect applies.

## Anything missing from the Horizon mod API

Proposed upstream issue titles, to be re-checked against the official
0.2 SDK before filing (the repo 404s, so none can be filed now):

1. `mod API: text input widget for custom screens (search, naming, typed dialogue)` —
   `ui` screens have text, buttons, item rows and single-pick lists
   only (`horizon.wit:128`, `docs/api/mods-reference.md:326`); a
   journal cannot offer search and dialogue cannot take typed replies.
2. `mod API: tell whether a player's client runs the mod's client half` —
   the snapshot's own "Not yet" list admits a screen opened for a
   client without the half just does not show (`docs/mods.md:1249`);
   the server cannot currently detect this to offer the chest-menu
   fallback automatically.
3. `mod API: richer custom screens (free layout, textures, sliders, slots)` —
   same "Not yet" list: screens beyond the four widget kinds; needed
   for a real rune-table layout with slots.

Not proposed (already present in the snapshot): key rebinding (in the
game, kept in `horizon-mods.txt`), HUD shapes, chest menus,
client↔server channels, per-mod storage/settings.

## Limits of this spike

- The snapshot was read, not run. All fork verdicts rest on its text
  (WIT plus reference plus guides plus in-tree example mods with
  tests), quoted at most a few short lines with `path:line`.
- Official 0.2 uses `mod_api::Hooks`, not the fork's WIT worlds —
  every name above must be re-checked against `.horizon/sdk/` once the
  repo is reachable (test plan §above, step 5).
- Key citations: `crates/horizon-mod-sdk/wit/horizon.wit:71`
  (`chat`), `:78` (`hud`), `:128` (`ui`), `:215` (`input`), `:282`
  (`render`), `:974` (`menus`), `:1389` (`network`);
  `docs/api/mods-reference.md:276`, `:326`, `:395`, `:407`, `:459`,
  `:1011`, `:1330`; `docs/mods.md:93`, `:907`, `:926`, `:1203`,
  `:1227`, `:1249`, `:1356`, `:1411`, `:1471`;
  `mods/official/zoom/src/lib.rs:82`,
  `mods/official/keystrokes/src/lib.rs:131`,
  `mods/official/recipes/src/lib.rs:334`,
  `crates/horizon-mod-sdk/examples/cells-ui/src/lib.rs:93`, `:117`,
  `crates/horizon-mod-sdk/examples/cells/src/lib.rs:1338`;
  official `https://playhorizon.dev/docs/mod-code`,
  `https://playhorizon.dev/docs/content-mods`,
  `https://playhorizon.dev/docs/apis` (fetched 2026-11-29) and
  `https://github.com/horizon-rust/horizon` (HTTP 404).

# Spike 02: Per-item data (rune slots and engraved runes)

Date: 2026-11-29.

**Sources and provenance.** Every finding below is labelled with where it comes from:

- **fork (snapshot b98aa12, API `horizon:mods@0.1.0`)** — a local read-only clone of
  the fork snapshot b98aa12, read with `grep`/`sed` only. Nothing from it was built,
  run, modified or executed. Its mod API is the WIT package `horizon:mods@0.1.0`
  (`crates/horizon-mod-sdk/wit/horizon.wit`), the generated reference
  `docs/api/mods-reference.md`, the guides `docs/api/mods.md`, `docs/mods.md`,
  `docs/native-mods.md`, the `cells` example (example read, not run) and the
  `horizon-mods`/`horizon-client` sources.
- **official docs (playhorizon.dev, API 0.2)** — fetched with `curl` on 2026-11-28.
  The modding book and the `horizon-mod-api` rustdoc still live in
  `github.com/horizon-rust/horizon`, which still returns **HTTP 404**
  (re-verified 2026-11-28, both the repo page and the GitHub API record),
  so anything the short docs pages do not say is unverified against the current API.

The two APIs differ a lot (the fork's server mods are `api = "0.3"`, experimental;
the official API is `api = "0.2"` with `mod_api::Hooks`). Treat the fork as evidence
of **what the engine can do**, not as the current API. A fork-only finding is at best
"present in the fork snapshot; not confirmed against the official 0.2 API" — which is
why every verdict below is Could not verify or Partly, never a confirmed Yes.
Where the fork and the official docs disagree, that is stated.

**Read, not run.** No fork code was built or run; no game or launcher command was run.
The sketch `docs/spikes/02-item-data/rune-data.rs` is our own dependency-free code,
compiled standalone (`rustc --test rune-data.rs -o rune-data-test`, rustc 1.100.1;
no game, no SDK), plus `curl` reads of public docs pages.

## Verdicts

| # | Question | Verdict |
|---|---|---|
| 1 | Custom data on an item stack from a code mod | **Could not verify** (fork shows it; official 0.2 not checkable) |
| 2 | Persisted in saves and containers; survives death, dropping, trading, moving | **Could not verify** (mechanism read, not run; official docs silent) |
| 3 | Synced to the client; client can read it (tooltips, effects) | **Partly** |
| 4 | Modifiable at a custom block; hooks on crafting, anvil, grindstone | **Partly** |
| 5 | Namespacing between mods | **Could not verify** (fork shows it; official docs silent) |
| 6 | Blocking/removing vanilla enchanting and anvil enchants | **Could not verify** (fork has no hook; official 0.2 not checkable) |
| 7 | Fallback if none of this works, and what it costs | **Partly** (fallbacks exist but are costly) |

Related sketches kept next to this document: `02-item-data/`.

### 1. Could not verify — can an item stack carry custom data from a code mod

Official docs: the **Mod code** page (playhorizon.dev/docs/mod-code, fetched 2026-11-28)
lists "Keep data on a player, an entity, a block entity, a chunk or a level" and points
at Attachments. **Item stacks are not on that list.** The book chapter it points to lives
in the 404 repo, so the official 0.2 answer is not checkable.

Fork: the capability is literally named for this. The generated API reference says
(fork, `docs/api/mods-reference.md:30`):

> `item-hooks` … act on the items it claims: their use and their blow, each tick
> held or worn, **and data of its own on each stack**

The WIT interface (fork, `crates/horizon-mod-sdk/wit/horizon.wit:1089-1110`, quoted
in short) defines `held-stack { item, count, data: list<u8> }`, `stack(player, slot)`
to read a claimed stack, and `set-data(player, slot, data)` to replace the mod's bytes
(none empties them). The guide (fork, `docs/mods.md:1138-1193`) states the mechanism:

> it keeps bytes of its own on each stack (energy in a tool, its mode):
> **a component on the stack**, so the bytes travel with it between slots,
> players and the world's saves — no file of their own.

The engine implements it as one NBT component per mod (fork,
`crates/horizon-client/src/game/server_mods.rs:378-399`): the key function is
`format!("horizon:{mod_id}")`, read by `mod_stack_data` and written by
`set_mod_stack_data` (empty removes it). The `cells` example is the worked example
(read, not run): a blaze rod holds an energy charge and a golden helmet works as a
shield, both as the mod's own bytes on the stack (fork,
`crates/horizon-mod-sdk/examples/cells/src/lib.rs:404-490`, `item_hooks_items` at
`:1163-1165`).

Limits, stated plainly (all fork): **experimental**, server-mods-only, fork
`api = "0.3"` (fork, `docs/api/mods-reference.md:6-38` capability table and
`docs/mods.md:1138-1152`); at most **4 KiB** per stack; a stack that carries data keeps
**count 1** (a split copies components to both halves, so a splittable charge would
double); at most **32 `set-data` writes per call**; reads/writes only **during the
server's hooks**; at most **256 claimed items** per mod; 41 addressable slots per player
(36 inventory, armour feet→head 36–39, off hand 40); `inventory-tick` delivers at most
**512 stacks per call**, round-robin (fork, `crates/horizon-mod-sdk/wit/horizon.wit:1160`
for `inventory-tick`). Two mods may claim the same item; each hears its hooks on it and
keeps its own bytes (fork, `docs/mods.md:1153-1154`).

The combat-adjacent hooks and their limits (fork, `crates/horizon-mod-sdk/wit/horizon.wit:1167`
for `hurt-entity`, `:1173` for `hurt`): `hurt-entity` fires only for a claimed item in
the **main hand**, and the replacement damage is capped — "kept to nothing and four
times vanilla's" (fork, `docs/mods.md:1168`). `hurt` (armour absorbs) hears only the
hurts the game funnels by type — "falling, firework rockets, magic and poison effects,
an ender pearl, the dragon, lightning, thorns" (fork, `docs/mods.md:1180`) — while
"damage the game funnels through its full hurt pipeline (mob melee, arrows, PvP)
reaching `player_hurt`" is explicitly **Not yet** (fork, `docs/mods.md:1197-1199`).
So in the fork snapshot an armour-rune defence stat **cannot react to mob melee, arrows
or PvP**. `held-stack` is only `{ item, count, data }` — a mod does **not** get readable
vanilla components (enchantments, names) on the stack through this API.

### 2. Could not verify — is it persisted in saves and containers, surviving death, dropping, trading, moving

Official docs: silent. The short pages say worlds are vanilla's format (APIs-at-a-glance
page) but nothing about per-stack mod data; the book is unreachable.

Fork: persistence falls out of the storage choice. The mod bytes are an ordinary
unmodelled entry of the stack's `components` compound. The item codec round-trips every
unmodelled component, including `horizon:*`: `components_tag` writes `d.other` back and
`decode_components` collects every non-`MODELLED` key into `other`, sorted (fork,
`crates/horizon-items/src/item_data.rs`, `MODELLED` list at `:79-98`, write-back and
collection in `components_tag`/`decode_components`; the NBT layer is
`crates/horizon-items/src/item_nbt.rs:18-60`: `item_to_nbt`, `item_from_nbt`,
`encode_items`, `decode_items`). Call sites using that one codec, all read, not run:

- **Player saves**: `crates/horizon-client/src/save.rs:2881-2915` loads
  `Inventory`/`equipment`/`EnderItems` through `item_from_nbt`, keeping `extra`
  (full `StackData`, i.e. including the mod component) per slot; `player_tag` at
  `:2938+` writes it back through the same codec. (Lines 2916-2937 are recipe-book,
  seed and mob-effect parsing, not inventory.)
- **Containers / block entities**: chests and the other storages serialise through
  `encode_items` / `item_to_nbt` (fork, `crates/horizon-client/src/save.rs:429-487`).
- **Death drops and item entities**: drops are saved stacks — `("Item", item_to_nbt(...))`
  (fork, `crates/horizon-client/src/entity_nbt.rs:1339`); mob equipment and inventories
  load through the same codec (fork, `crates/horizon-client/src/entity_nbt.rs:954-1064`;
  `:1059` is a load site for mob inventories, cited as load-side evidence).
- **Trading**: inferred, not shown — the trading parity probe round-trips offers through
  `item_to_nbt` (fork, `crates/horizon-client/examples/probe/trading_fixture.rs:94`),
  which is a vanilla-parity fixture, not a test of mod bytes surviving a trade.
- **Mod reload**: the `cells` script test only *states* the expectation — "the charge
  survives a restart of the mod, for it is on the stack, not in the mod" (fork,
  `crates/horizon-mod-sdk/examples/cells/tests/items.toml`); the test was read, not run.

Moving between inventories moves the whole stack (components included); the guide says
the bytes travel "between slots, players and the world's saves" (fork,
`docs/mods.md:1145`). Ender-chest contents use the same codec (covered). Shulker boxes
carry nested stacks through `minecraft:container`, which the codec models (shulker
contents round-trip as stacks, so the bytes ride along — inferred from the codec, not
from a shulker-specific test). Item frames were not checked. Anything that duplicates a
stack (splitting, crafting outputs) duplicates the bytes by design — hence the count-1
rule, which suits rune gear (weapons and armour do not stack anyway).

### 3. Partly — is it synced to the client, and can the client read it

Official docs: silent on per-stack sync; the short pages describe client mods (draw,
play sounds, read keys) but no stack-data access. Book unreachable.

Fork: **the owning player's client is told.** The guide (fork, `docs/mods.md:1192-1193`):

> a vanilla client doesn't see the component, and **the player's own client is told
> each change**.

The engine comment agrees (fork, `crates/horizon-client/src/game/server_mods.rs:650-653`):
each `set-data` write goes back "into the player it belongs to, **whose client is told
on their next flush**". A vanilla client ignores the unknown `horizon:*` component
harmlessly, so the bytes survive on mixed servers. Who sees what: a vanilla client
ignores the unknown component, but it also does not see a server mod's blocks at all
— "A vanilla client does not see a server mod's blocks (registry sync is not built:
a Horizon client needs the same `.hmod` on" (fork, `docs/mods.md:1356-1358`). So on
a mixed server the rune table block and custom rune weapons are invisible (or
placeholders) to vanilla clients; only Horizon clients with the mod see them.

**The client cannot use it for tooltips.** Explicitly "Not yet" (fork,
`docs/mods.md:1194-1199`): "the item's name or lore from its data (a charge shown in
the name)". The words `tooltip`/`lore` appear nowhere in the WIT
(`grep -nE 'tooltip|lore' crates/horizon-mod-sdk/wit/horizon.wit` → no matches), so
there is no tooltip hook anywhere. A rune's element/tier cannot be rendered into the
item's own tooltip by a mod in the fork snapshot.

**Client mods cannot read the bytes directly.** The client worlds (`horizon-mod`,
`horizon-ui-mod`; fork, `docs/api/mods-reference.md:40-52,173-186`) never import
`item-hooks`. The client's view of the held item is `{ id, count, slot }` only — no
data field (fork, `crates/horizon-mod-sdk/wit/horizon.wit:215-231`, `interface input`).
The raw `components` string is visible only in two display-only records (recipe-viewer
`browser.stack`, hologram `displays.item-stack`), not for the player's inventory.

**The sanctioned sync path is `network` to the mod's own client half.**
`network::send-to(player, channel, bytes)` reaches a Horizon client (vanilla clients are
an error, not a crash); the client half hears `network-received` and can redraw a `ui`
screen (fork, `docs/mods.md`, "Network and screens" section; WIT
`crates/horizon-mod-sdk/wit/horizon.wit:1389-1425`). Server must not trust client
messages; 30,000 bytes/message, 64 messages (256 KiB) per call.

What this means in practice: no "Engraved: Fire II" inside the item tooltip itself.
The available rungs are (1) menu-slot name+lore via `MenuItem::named` (fork,
`crates/horizon-mod-sdk/src/lib.rs:694-715`), (2) a client-half `ui` screen fed by
`network` messages, (3) `effects` particles / `displays` holograms driven by
server-side `inventory-tick` reads of the bytes. Fallback cost: code only, but the
in-inventory tooltip stays vanilla until the API grows — hence a `mod API:` proposal
in §"Anything missing".

### 4. Partly — can the data be modified at a custom block, or by crafting, anvil, grindstone hooks

Official docs: the short pages confirm content blocks and "behaviour" hooks in general
(Mod code page table: "Give your own blocks, items or entities behaviour"), but name no
crafting/anvil/grindstone hook. Book unreachable.

Fork: the rune-table loop exists. The table is a content-mod block (copy a
template with **no right-click action**, e.g. lodestone as the `cells` example does —
otherwise the block's own vanilla use swallows the click before any item hook fires);
its per-placement state is `block-entities` data (fork,
`crates/horizon-mod-sdk/wit/horizon.wit:699-712`). The menu is `menus::open` (chest
menus every client shows, vanilla included) or `menus::open-inventory` bound to the
table's `items` inventory (`Storage`/`Input`/`Output` slots; fork, reference `menus` and
`items` sections and `docs/mods.md:907-956`). Note the guide text lags the WIT here: it
still says "Not yet: slots players put their own items in" (fork, `docs/mods.md:925`)
while the generated reference and the WIT already define `open-inventory` — the
reference is generated from the WIT (header comment at
`docs/api/mods-reference.md:1`), so it wins. Table-specific recipes can come from
`machine-recipes` data files (`data/<id>/recipe/`, fork, `cells` example
`data/cells/recipe/grind/*.json`).

**Chosen write route (one route, because the two hooks are mutually exclusive): the
table does NOT take the block's use; engraving opens from the item hook.**
The player holds the claimed weapon and right-clicks the table, so
`item-events.used-on-block` fires with the weapon's `held-stack` (bytes included) plus
the block position/state (fork, `crates/horizon-client/src/game/server_mods.rs:1008-1020`,
via `mod_data_of`); the mod checks the block is its own table
(`block_entities::get`) and opens the menu; `menu-events.clicked` applies the
engraving via `set-data` on the player's slot. This mirrors the `cells`
`item_used_on_block` pattern (fork,
`crates/horizon-mod-sdk/examples/cells/src/lib.rs:1192-1217`, example read, not run).

The two hooks are mutually exclusive: a block whose use a mod takes
**wins over the item**, so the item hook hears nothing — "that mod hears `block_used`,
this one nothing" (fork, `crates/horizon-mod-sdk/wit/horizon.wit:1147-1149`; game side
at `crates/horizon-client/src/game/server_mods.rs:737-741`, "`mod_block_use` already
ran"). The table-first route is rejected on that ground, not on slot discovery:
the chosen route scans too. `held-stack` carries no slot (fork,
`crates/horizon-mod-sdk/wit/horizon.wit:1089-1096`) and `used-on-block` gives none
(fork, `horizon.wit:1153`), so the mod must find the weapon's slot itself — exactly
what the fork's own `cells` example does: `held_slot` loops the hotbar (slots 0..9,
armour 36..39 for helmets) for the first matching stack, with the comment "a hook
hears the stack, not its slot, so this scans for it" (fork,
`crates/horizon-mod-sdk/examples/cells/src/lib.rs:474-486`, comment at `:1050-1053`).
Failure scenario: two same-id claimed weapons in the hotbar — after the menu click,
`set-data` engraves the first match, not necessarily the held one. Mitigations:
record the slot and the bytes at menu open and re-check the bytes are unchanged at
click time (refuse and re-open on mismatch), or require a unique match and refuse
to open the menu otherwise. Trade-off of the chosen route: right-clicking
the table empty-handed or with an unclaimed item does nothing (no menu) — acceptable,
since engraving requires holding the weapon, and the menu can say so; and a sneaking
player keeps vanilla's use, so sneak-click never engraves (fork,
`docs/mods.md:1160-1164`: "a sneaking player keeps vanilla's use"). (A stack parked
*inside* the table's own inventory could instead be rewritten whole with `items::set`,
which takes a full item+count+components string — workable but fiddly component-string
surgery; not the primary path.) The fork's script harness drives `use_block` and
`use_item` as independent step parts (fork, `crates/horizon-mods/src/testing.rs:767-828`)
and does not model "block wins", so a harness sketch using both paths would pass there
and fail in the game — the sketch in `02-item-data/` uses only the item-hook path.

**Crafting / anvil / grindstone hooks: none found.** The WIT has no event or import for
crafting results, anvil combines, grindstone removal or enchanting-table use:
`grep -nE 'crafting|anvil|grindstone' crates/horizon-mod-sdk/wit/horizon.wit` hits
only `:474-475` (recipe kinds `crafting-shaped`/`crafting-shapeless`), `:488` (recipe
book tab comment), `:529` (`place` comment), `:594` (crafting-grid comment) and `:1669`
(a sound id, `minecraft:block.anvil.land`); no hook or event. `server-events`
registration covers only tick/joins/chat/block-broken/block-placed/commands (fork,
`crates/horizon-mod-sdk/wit/horizon.wit:1270-1338`; the client `horizon-mod` world
follows after). The `recipes` capability is client-side, read-only plus `place` (fill
the open grid) and creative-mode `give` (fork, `horizon.wit:463-544`). The game-side
stations file (`crates/horizon-client/src/game/stations.rs`, not `src/stations.rs` —
whose `:510` match is about content namespaces, unrelated) contains no mod call in the
anvil-result path. So a mod can neither observe, veto, nor rewrite a crafting/anvil/
grindstone outcome in the fork snapshot. Engraving must live in the mod's own block +
menus, not in vanilla stations — which matches the rune-table design.

### 5. Could not verify — how is data from different mods kept apart

Official docs: silent on per-item keys. The Attachments concept the Mod code page names
is per-mod namespaced storage by description, but per-item keys are not described
anywhere reachable.

Fork: separation is by component key. Each mod's bytes live under its own
`horizon:<mod_id>` key (fork, `crates/horizon-client/src/game/server_mods.rs:378-380`),
read/written only with that mod's id, and `stack`/`set-data` refuse slots holding no
claimed item of the calling mod (fork, `crates/horizon-mods/src/runtime.rs:4887-4930`).
Two mods claiming the same item each keep their own bytes on the same stack (fork,
`docs/mods.md:1153-1154`). There is no cross-write primitive, so one mod cannot corrupt
another's bytes through this API.

**Design-relevant consequence: only the mod that claims an item and wrote the bytes can
read them.** `hurt-entity` delivers the claimant its own bytes, and `stack(player, slot)`
is likewise per-mod (fork, `crates/horizon-mods/src/runtime.rs:4891-4899`,
`stack(&self, player, slot, mod_id)` behind the `PlayerItems` trait). So the
"shared payload" idea is wrong as stated: `rpg_runes` itself must claim every weapon
and armour id (vanilla or content-mod ids — claims take any namespaced id, fork,
`horizon.wit:1141-1144`) and apply the rune effects itself in `hurt-entity`/`hurt`/
`inventory-tick`. `rpg_weapons` / `rpg_armor` cannot read the bytes directly; they can
only receive digests over the `inter-mod` bus (bytes on a channel, sender id attached,
"must not trust", fork, `crates/horizon-mod-sdk/wit/horizon.wit:1591-1623`). This fits
`docs/architecture.md` ("rpg_runes: a rune system for any weapon or armour, including
vanilla ones") — but it means `rpg_runes` owns the claim list. Slot counts by rarity
reach `rpg_runes` either as a built-in id table (duplicate the six rarity tiers;
works with zero `rpg_weapons`/`rpg_armor` installed, per the standalone rule) or,
when present, as an optional `inter-mod` query answered by the owning mod — table by
default, call as enhancement. `rune-data.rs` in `02-item-data/` was corrected
accordingly: it is the canonical payload format written and read by `rpg_runes` only.

### 6. Could not verify — can vanilla enchanting and anvil enchants be blocked or removed

Official docs: silent. No enchanting/anvil hook is named on any short page; the book
(404) would hold the hook list.

Fork: no hook found. Enchantments are ordinary modelled stack data
(`StackData.enchantments / stored_enchantments / repair_cost`, fork,
`crates/horizon-items/src/item_data.rs:11-56`, with `enchant()` and
`set_crafting_enchantments()` helpers). The enchanting table, anvil and grindstone run
the vanilla rules in `crates/horizon-client/src/game/stations.rs` (anvil-result
computation; enchanting offers via `stations::enchant_offers`, parity fixture
`crates/horizon-client/examples/probe/enchanting_fixture.rs`); no step calls into mods.
`set-data` writes **only the mod's own bytes** — it cannot touch
`minecraft:enchantments`, so a mod cannot strip enchants from a claimed stack, and
there is no whole-stack rewrite for player inventories (`items::set` covers only the
mod's own block-entity inventories).

So "runes replace enchantments" cannot be enforced in the fork snapshot: a player could
enchant a rune weapon on top, and an anvil could add enchants to it. Fallbacks and
their costs: (a) leave vanilla enchanting active — zero code, but breaks the design
decision and doubles the power budget (enchant + rune on one weapon); (b) refuse to
engrave enchanted items (and ignore rune effects on enchanted stacks) — cheap,
player-visible, but the enchant stays and the item looks half-supported; (c) overwrite
behaviour only — `hurt-entity` can already replace the damage number (within its
0-to-4× cap, §1), so rune balance can *account for* enchants without removing them.
None of these removes the enchant, hence a `mod API:` proposal below.

### 7. Partly — fallback if none of this works, and what it costs

Official docs: not applicable (fallbacks are our design options).

Fork: `saved-data` capacity bounds come from its interface (fork,
`crates/horizon-mod-sdk/wit/horizon.wit:956-973`: 64 KiB per key, 256 keys, 1 MiB
per mod); the identity-collision and visibility costs below are evaluated against
fork primitives. Neither fallback built.

**Fallback A — pre-baked item variants (content only).** One content item per
(weapon × rarity × slot-count × engraved-rune combination). Cost is combinatorial:
11 weapon families × 6 rarities × even 3 slot-counts × a handful of single-rune
engravings already exceeds a thousand items, and multi-rune combinations are
unrepresentable. Loot tables, recipes and lang entries scale with it. No code needed,
works on any client, but it caps the design at "a few fixed engraved variants" and
kills free engraving/removal. Verdict: does not scale; acceptable only for a fixed
rune-item showcase, not for the rune system.

**Fallback B — data on the player keyed by item identity (`saved-data`).**
Capacity is fine: the fork's `saved-data` allows 64 KiB per key, 256 keys,
1 MiB per mod (fork, `crates/horizon-mod-sdk/wit/horizon.wit:956-973`). 40 players ×
41 slots × ~24 bytes of rune payload ≈ 40 KiB — fits one key, let alone 256. The costs
are correctness, not capacity: an item is identifiable only by (item id + components +
count), so two identical rune-less swords swap identities freely; anything the server
cannot see — villager trading, death drops picked up by others, chests while offline,
merges/splits — silently detaches or clones the data; and only online players'
inventories are visible (`inventory-tick`), never chests, the ground, or other players'
hands except through the same lens. Every edge needs reconciliation code and still
dupes. Verdict: workable for an MVP if per-stack bytes are missing, but a permanent
source of dupe-class bugs; prefer pushing for the API.

**Fallback for tooltips specifically** (if bytes exist but name/lore-from-data does not):
show the engraving in the rune-table menu (`MenuItem::named` lore), in chat feedback,
and on the client-half `ui` screen via `network` — no inventory tooltip. Cost: UX only.

## Can the rune design in docs/design.md section 4 be built, and with what limits?

Short answer: mostly, but the following points need the maintainer's call.

1. **"Runes replace vanilla enchantments" cannot be enforced** (§6). No hook blocks the
   enchanting table, anvil or grindstone, and no API strips enchants. The maintainer
   must decide: leave vanilla enchanting active alongside runes (design conflict, power
   creep), refuse engraving on enchanted items (half-supported look), or file the
   `mod API:` issue and wait.
2. **Armour runes cannot react to mob melee, arrows or PvP** (§1: `hurt` hears only
   funnelled typed damage; mob-melee/arrows/PvP reaching it is "Not yet"). Defence and
   stats that apply continuously (health from Earth, thorns-style retaliation checked in
   `inventory-tick`, on-hit weapon effects via `hurt-entity` within its 0–4× cap) work;
   reactive armour procs against ordinary attacks do not. The maintainer must decide
   whether the armour design is re-scoped to passive stats plus tick-based effects, or
   waits on the API.
3. **Only the claiming mod reads the bytes** (§5). `rpg_runes` must claim every weapon
   and armour id and apply effects itself; partners get digests over `inter-mod`.
   Slot counts by rarity default to a built-in id table (standalone-safe), with an
   optional inter-mod query as enhancement. The maintainer must confirm `rpg_runes`
   owning that claim list (it matches architecture.md's "any weapon or armour, including
   vanilla ones").
4. **Tooltips cannot show runes** (§3). Engraving display moves to the rune-table menu,
   chat and the client-half screen. The maintainer must accept rune info living outside
   the item tooltip until the API grows.
5. **Everything rests on the fork's experimental `item-hooks`** (`api = "0.3"`,
   experimental). If the official 0.2 API lacks it, fallbacks A/B apply with the costs
   in §7. The maintainer must decide whether M1 starts before the 0.2 book is readable.
6. **Vanilla clients do not see mod blocks or items** (§3: fork,
   `docs/mods.md:1356-1358` — registry sync is not built; a Horizon client needs the
   same `.hmod`). The rune table and custom weapons are invisible to vanilla clients.
   The maintainer must decide whether rune content requires the Horizon client, or
   whether the design needs a vanilla-visible presentation.

## Anything missing from the Horizon mod API

Proposed upstream issue titles (all `mod API:`-prefixed, per project convention).
Justification: fork snapshot b98aa12 has none of these; official 0.2 docs neither
confirm nor deny them (book unreachable).

1. `mod API: per-item custom data on stacks (rune slots, engraved runes)` — the
   `item-hooks`-style bytes-on-stack (`stack`/`set-data`, namespaced component key,
   saved/synced with the stack) if 0.2 lacks it. This spike's top dependency.
2. `mod API: tooltip (name/lore) lines contributed from a mod's per-stack data` —
   read-only enrichment of the item tooltip from the same bytes (the fork's "Not yet:
   the item's name or lore from its data", `docs/mods.md:1197`).
3. `mod API: hooks to observe/veto crafting, anvil, grindstone and enchanting-table
   outcomes, and to remove enchantments` — needed for "runes replace enchantments".
4. `mod API: whole-stack write (or vanilla-component edit) for a claimed player-held
   stack` — lets a rune table strip/convert enchants in place instead of refusing them.
5. `mod API: client-side read access to the calling mod's own bytes on held/worn
   stacks` — lets the client half render rune effects/tooltips without a `network`
   round-trip per stack per tick.

## Test plan (to run once the tool, the game and the official API are available)

Each item: steps, expected result, pass/fail threshold. All fork-behaviour items are
unverified until run; the last item covers the 0.2 API gap.

1. **Engrave → drop → pick up → relog.** Engrave Fire I on a claimed sword at the rune
   table; drop it; pick it up; leave and rejoin (or restart the world). Expected: the
   bytes read back identical after every step (`command runes` reports the same slots
   and engraving). Pass: 5/5 repetitions identical.
2. **Split-stack write refusal.** Hold 2 identical unengraved claimed rods; attempt the
   engraving write path. Expected: `set-data`-style write refused (count-1 rule), no
   bytes on either half. Pass: refused in 3/3 attempts; no duplicated payload observed.
3. **Anvil on an engraved sword.** Engrave, then add a vanilla enchant at an anvil.
   Expected (fork behaviour): the enchant sticks, the rune bytes are untouched, both
   show. Pass: bytes identical before/after in 3/3 attempts — documents that replacement
   cannot be enforced.
4. **Tooltip cannot show runes.** Engrave and hover the item. Expected: no rune line in
   the tooltip (fork "Not yet"). Pass: absent in both Horizon and vanilla clients.
5. **Trade an engraved item.** Trade an engraved sword to/from a villager (or
   player-to-player handoff through a container). Expected: bytes travel with the stack.
   Pass: identical bytes after 3/3 trades.
6. **Ender chest, shulker box, item frame.** Park an engraved item in each, reload the
   world, retrieve. Expected: bytes identical (same codec saves the carried item).
   Pass: identical bytes in 3/3 attempts per container; a failure re-opens the
   container-coverage question for frame/chest-transported runes.
7. **Claim conflicts.** Two test mods claim the same item; each writes its bytes.
   Expected: each reads back only its own bytes; hooks fire for both. Pass: no
   cross-read in 3/3 attempts.
8. **Tick budget over 512 stacks.** Spread 600 claimed stacks across several players'
   inventories (over the 512-per-call cap); run `inventory-tick`. Expected: every
   stack reported within ceil(600/512) = 2 ticks, round-robin. Pass: full coverage
   within 2 ticks in the log in 3/3 runs.
9. **Official 0.2 re-check.** Once the modding book/rustdoc is reachable, re-check
   every Could not verify verdict above against `mod_api::Hooks`: per-stack bytes,
   tooltip contribution, crafting/anvil/grindstone/enchant hooks, whole-stack write,
   client-side byte read. Expected: each verdict promoted to Yes/No/Partly with a docs
   link. Pass: no verdict still resting on the fork alone.

## Limits to carry into the design

- Rune gear never stacks (count-1 rule) — fine for weapons/armour, rules out
  stackable rune charms carrying per-stack data (make charms unstackable or key them
  differently).
- 4 KiB is generous: an 8-slot rune payload (version + 8 × (element, tier)) is
  under 20 bytes; even JSON-ish encodings fit hundreds of times over.
- Only online players' held/worn stacks are visible, at 512 stacks per tick
  round-robin — rune effects that must apply in combat use the dedicated hooks
  (`hurt-entity` within its 0–4× cap, `hurt` for funnelled damage only); do not poll
  `inventory-tick` for combat timing. Mob melee, arrows and PvP never reach `hurt`.
- The ender chest, shulker boxes and item frames were not individually verified;
  they share the codec, but re-verify on the official API before relying on them
  (test plan item 6).
- API-version risk stands: everything fork-side is unconfirmed until the 0.2 book or
  rustdoc is readable (test plan item 9). `item-hooks` is experimental, fork
  `api = "0.3"`. If 0.2 contradicts the fork, the §7 fallbacks apply.

## Files

- `docs/spikes/02-item-data.md` (this file)
- `docs/spikes/02-item-data/rune-data.rs` — dependency-free sketch of the canonical
  rune payload format written and read by `rpg_runes` (version byte, slot count,
  (element, tier) pairs, 8 slots max, hard size cap). Other mods must NOT read these
  bytes directly (§5); they receive digests over `inter-mod`. Compiled and tested
  standalone: `rustc --test rune-data.rs -o /tmp/rune-data-test` (no game, no SDK).
- `docs/spikes/02-item-data/rune-table-test.toml` — unrunnable sketch of the script
  test that would verify engraving end-to-end in the fork harness's style (step parts
  `hold`/`use-item`/`click` and `expect` keys `told`/`feedback`, per
  `crates/horizon-mods/src/testing.rs:1232-1328,1412-1470`; there is no `expect.menu`
  key — `Expect` denies unknown fields). Kept as text because the harness is
  unavailable; uses only the item-hook path (§4 chosen route).

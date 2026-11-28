# Spike 02: Per-item data (rune slots and engraved runes)

Date: 2026-11-29. Machine: Windows 11, Git Bash (same worktree as spike 01).

**Sources and provenance.** Every finding below is labelled with where it comes from:

- **fork (snapshot b98aa12, API `horizon:mods@0.1.0`)** — the third-party snapshot at
  `C:/Users/molna/Documents/mc-rpg-mod-refs/horizon-fork`, read read-only
  (`grep`/`sed` only; nothing built, run or modified). Its mod API is the WIT package
  `horizon:mods@0.1.0` (`crates/horizon-mod-sdk/wit/horizon.wit`), the generated reference
  `docs/api/mods-reference.md`, the guides `docs/api/mods.md`, `docs/mods.md`,
  `docs/native-mods.md`, the `cells` example and the `horizon-mods`/`horizon-client` sources.
- **official docs (playhorizon.dev, API 0.2)** — fetched with `curl` on 2026-11-29.
  The modding book and the `horizon-mod-api` rustdoc still live in
  `github.com/horizon-rust/horizon`, which still returns **HTTP 404**
  (re-verified 2026-11-29, both the repo page and the GitHub API record),
  so anything the short docs pages do not say is unverified against the current API.

The two APIs differ a lot (the fork's server mods are `api = "0.3"`, experimental;
the official API is `api = "0.2"` with `mod_api::Hooks`). Treat the fork as evidence
of **what the engine can do**, not as the current API. A fork-only finding is therefore
at best **Likely**: "present in the fork snapshot; not confirmed against the official 0.2 API".
Where the fork and the official docs disagree, that is stated.

**Nothing was executed.** No `cargo` run of fork code, no game, no launcher command.
The only executed code in this spike is `docs/spikes/02-item-data/rune-data.rs`,
our own dependency-free sketch, compiled standalone with the machine's `rustc 1.100.1`
(`rustc --test rune-data.rs`), plus `curl` reads of public docs pages.

## Verdicts

| # | Question | Verdict |
|---|---|---|
| 1 | Custom data on an item stack from a code mod | **Likely yes** (fork: `item-hooks` bytes-on-stack; official 0.2: not confirmed) |
| 2 | Persisted in saves and containers; survives death, dropping, trading, moving | **Likely yes** (mechanism verified by code reading at five call sites; not run) |
| 3 | Synced to the client; client can read it (tooltips, effects) | **Partly** (owner's client is told; vanilla clients ignore it; no tooltip hook; client mods cannot read the bytes directly) |
| 4 | Modifiable at a custom block; hooks on crafting, anvil, grindstone | **Partly** (rune-table loop exists; crafting/anvil/grindstone hooks: none found) |
| 5 | Namespacing between mods | **Likely yes** (`horizon:<mod_id>` component key; each mod keeps its own bytes) |
| 6 | Blocking/removing vanilla enchanting and anvil enchants | **No hook found** (fork has none; official 0.2 unverified) |
| 7 | Fallback if none of this works | Pre-baked variants or player-keyed data; costs quantified below |

Related sketches kept next to this document: `02-item-data/`.

### 1. Can an item stack carry custom data from a code mod? — Likely yes

How verified (fork): the capability is literally named for this. The generated API
reference says (fork, `docs/api/mods-reference.md:30`):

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
`set_mod_stack_data` (empty removes it). The `cells` example is the minimal working
example: a blaze rod holds an energy charge and a golden helmet works as a shield,
both as the mod's own bytes on the stack (fork,
`crates/horizon-mod-sdk/examples/cells/src/lib.rs:404-490`), driven through a script
test (`tests/items.toml`, quoted in §2).

How verified (official docs): the **Mod code** page's hook table (official docs,
playhorizon.dev/docs/mod-code, fetched 2026-11-29) lists
"Keep data on a player, an entity, a block entity, a chunk or a level" and points at
Attachments. **Item stacks are not on that list.** The book chapter it points to lives
in the 404 repo, so it could not be read. The official 0.2 API is therefore
**Could not verify** for this question; the verdict rests on the fork.

Hard limits (fork; all in `horizon.wit` comments or `crates/horizon-mods/src/runtime.rs:335-344`):
at most **4 KiB** per stack, a stack that carries data keeps **count 1**
(a split copies components to both halves, so a splittable charge would double),
at most **32 `set-data` writes per call**, reads/writes only **during the server's hooks**,
at most **256 claimed items** per mod, 41 addressable slots per player
(36 inventory, armour feet→head 36–39, off hand 40), `inventory-tick` delivers at most
**512 stacks per call**, round-robin. Two mods may claim the same item; each hears its
hooks and keeps its own bytes (fork, `docs/mods.md`, Claims bullet).

### 2. Is it persisted — saves, containers, death, dropping, trading, moving? — Likely yes

How verified (fork): persistence falls out of the storage choice. The mod bytes are an
ordinary unmodelled entry of the stack's `components` compound. The item codec
round-trips every unmodelled component, including `horizon:*` (fork,
`crates/horizon-items/src/item_data.rs`: `components_tag` writes `d.other` back;
`decode_components` collects every non-`MODELLED` key into `other`, sorted).
Call sites using that one codec, all read-only verified:

- **Player saves**: `save.rs:2881-2934` loads `Inventory`/`equipment`/`EnderItems`
  through `item_from_nbt` keeping `extra` (full `StackData`, i.e. including the mod
  component) per slot; `player_tag` writes it back through the same codec.
- **Containers / block entities**: `save.rs:429-487` serialises chests and the other
  storages through `encode_items` / `item_to_nbt` — the same codec.
- **Death drops and item entities**: `entity_nbt.rs:1339,1813` (`("Item", item_to_nbt(...))`),
  equipment `723-734`, mob inventories `1059` — drops are saved stacks, so the bytes ride along.
- **Trading**: the trading parity probe round-trips offers through `item_to_nbt`
  (fork, `crates/horizon-client/examples/probe/trading_fixture.rs:94`).
- **Mod reload**: the `cells` script test charges a staff, attacks with it, then
  `reload = true` and expects the charge to survive —
  "the charge survives a restart of the mod, for it is on the stack, not in the mod"
  (fork, `crates/horizon-mod-sdk/examples/cells/tests/items.toml`).

Moving between inventories moves the whole stack (components included); the guide says
the bytes travel "between slots, players and the world's saves" (fork, `docs/mods.md:1145`).

Limits and honest gaps: this is code-reading, not a run — no save was written and
reloaded here. Ender-chest contents use the same codec (covered). Item frames were not
checked specifically. Anything that duplicates a stack (splitting, crafting outputs)
duplicates the bytes by design — hence the count-1 rule, which suits rune gear
(weapons and armour do not stack anyway).

### 3. Is it synced to the client; can the client read it? — Partly

**The owning player's client is told.** The guide (fork, `docs/mods.md:1192-1193`):

> a vanilla client doesn't see the component, and **the player's own client is told
> each change**.

The engine comment agrees (fork, `server_mods.rs:650-653`): each `set-data` write goes
back "into the player it belongs to, **whose client is told on their next flush**".
A vanilla client ignores the unknown `horizon:*` component harmlessly, so mixed
servers keep working.

**The client cannot use it for tooltips.** Explicitly "Not yet" (fork, `docs/mods.md:1194-1199`):
"the item's name or lore from its data (a charge shown in the name)". There is no
tooltip hook anywhere in the WIT (`grep -i tooltip|lore` over `horizon.wit` finds only
a `menu-item` doc example). So a rune's element/tier cannot be rendered into the
item's own tooltip by a mod in the fork snapshot.

**Client mods cannot read the bytes directly.** The client worlds (`horizon-mod`,
`horizon-ui-mod`; fork, `docs/api/mods-reference.md:40-52,173-186`) never import
`item-hooks`. The client's view of the held item (`input.held`, fork, `horizon.wit:215-231`)
is `{ id, count, slot }` only — no data field. The raw `components` string *is* visible
in two display-only records (`browser.stack`, `displays.item-stack`), but those are
for recipe viewers and holograms, not the player's inventory.

**The sanctioned sync path is `network` to the mod's own client half.**
`network::send-to(player, channel, bytes)` reaches a Horizon client (vanilla clients
are an error, not a crash); the client half hears `network-received` and can redraw a
`ui` screen (fork, `docs/mods.md`, "Network and screens"). Server must not trust
client messages; 30,000 bytes/message, 64 messages (256 KiB) per call (fork,
`horizon.wit:1389-1425`).

What this means for tooltips and effects: in the fork snapshot there is no way to put
"Engraved: Fire II" into the item tooltip itself. The available rungs are
(1) chat/menu text (a menu slot's name+lore via `MenuItem::named`, fork,
`horizon-mod-sdk/src/lib.rs:694-715`), (2) a client-half `ui` screen fed by `network`
messages, (3) `effects` particles / `displays` holograms driven by server-side
`inventory-tick` reads of the bytes. Fallback cost: none in code complexity, but the
in-inventory tooltip stays vanilla until the API grows — hence a `mod API:` proposal below.

### 4. Can it be modified at a custom block, or by crafting/anvil/grindstone hooks? — Partly

**Rune-table loop: yes (Likely).** All pieces exist in the fork snapshot:

- The table itself is a content-mod block; its per-placement state is `block-entities`
  data (fork, `horizon.wit:699-712`).
- Right-click is taken over: `block-use-events.uses` names the blocks whose use the mod
  takes ("A click on one does nothing else in the game"), `used` hears it with the
  block's data (fork, `horizon.wit:1218-1241`); the guide's example is exactly this —
  "A right click on a `cells` lodestone opens its menu" (fork, `docs/mods.md`, Blocks section).
- The engraving UI is `menus::open` (chest menus every client, vanilla included, shows),
  or `menus::open-inventory` bound to the table's `items` inventory
  (`Storage`/`Input`/`Output` slots; fork, reference `menus`/`items` sections and
  `docs/mods.md:907-956`). Note the guide text lags the WIT here: it still says
  "Not yet: slots players put their own items in" while the generated reference and the
  WIT already define `open-inventory` — the reference is generated from the WIT, so it wins.
- The write path: the player holds the weapon (a claimed item) and clicks the table,
  so `item-events.used-on-block` fires with the weapon's `held-stack` including the
  mod's bytes (fork, `server_mods.rs:1008-1020`, via `mod_data_of`), the mod checks the
  block is its table (`block_entities::get`), and calls `set-data` on the player's slot.
  A stack parked *inside* the table's inventory can instead be rewritten whole with
  `items::set` (item+count+components string), which the table owns — workable but
  fiddly (the mod does its own component-string surgery there).
- Table-specific recipes can come from `machine-recipes` data files
  (`data/<id>/recipe/`, fork, `cells` example `data/cells/recipe/grind/*.json`).

**Crafting / anvil / grindstone hooks: none found (No).** The WIT has no event or import
for crafting results, anvil combines, grindstone removal, or enchanting-table use:
`grep -i "craft|anvil|grindstone"` over `horizon.wit` finds only recipe *kinds*
(`crafting-shaped`, …) and comments. `server-events` registration covers only
tick/joins/chat/block-broken/block-placed/commands (fork, `horizon.wit:1270-1362`).
The `recipes` capability is client-side, read-only plus `place` (fill the open grid)
and creative-mode `give` (fork, `horizon.wit:463-544`). `stations.rs` computes anvil
results with no mod call in the path (`grep -n "mod_\|mods\." stations.rs` → empty).
So a mod cannot observe, veto, or rewrite a crafting/anvil/grindstone outcome in the
fork snapshot. Engraving must therefore live in the mod's own block + menus, not in
vanilla stations — which matches the design (rune table).

### 5. How is data from different mods kept apart? — Likely yes

How verified (fork): separation is by component key. Each mod's bytes live under its own
`horizon:<mod_id>` key (`server_mods.rs:378-380`), read/written only with that mod's id,
and `stack`/`set-data` refuse slots holding no claimed item of the calling mod
(fork, `crates/horizon-mods/src/runtime.rs:4887-4930`). Two mods claiming the same item
each keep their own bytes on the same stack (fork, `docs/mods.md`, Claims bullet).
`set-data` validates size (4 KiB) and budget (32/call) per caller, so one mod cannot
corrupt another's bytes through this API — there is simply no cross-write primitive.
Mods that *want* to share do it explicitly and untrustedly over the `inter-mod` bus
(bytes on a channel, sender id attached, "A mod must not trust what another mod sends",
fork, `horizon.wit:1591-1638` and `docs/mods.md:1362-1428`).

Official 0.2: the attachments concept the docs name is per-mod namespaced storage by
description ("Keep data on a player, …"), but per-item keys are not described anywhere
reachable — Could not verify against 0.2, hence Likely, not Confirmed.

### 6. Can vanilla enchanting and anvil enchants be blocked or removed? — No hook found

How verified (fork): enchantments are ordinary modelled stack data
(`StackData.enchantments / stored_enchantments / repair_cost`, fork,
`crates/horizon-items/src/item_data.rs:11-56`, with `enchant()`, `set_crafting_enchantments()`,
`repair_cost()` helpers). The enchanting table, anvil and grindstone run the vanilla
rules in `stations.rs` (anvil result computation, enchanting offers via
`stations::enchant_offers`, parity fixture `enchanting_fixture.rs`); no step calls into
mods. `set-data` writes **only the mod's own bytes** — it cannot touch `minecraft:enchantments`,
so a mod cannot strip enchants from a claimed stack through the item API either,
and there is no whole-stack rewrite for player inventories (`items::set` covers only
the mod's own block-entity inventories).

So in the fork snapshot, "runes replace enchantments" cannot be enforced by blocking:
players could enchant a rune weapon on top, and an anvil could add enchants to it.
The honest verdict against the current API is **Could not verify** (the 0.2 hook list
is in the unreachable book), but the fork gives no reason for optimism — file under
missing API rather than design around it silently.

Fallbacks and their costs: (a) leave vanilla enchanting active — zero code, but breaks
the "runes replace enchantments" design decision and doubles the power budget
(enchant + rune on one weapon); (b) refuse to engrave enchanted items and refuse to
honour rune effects on enchanted stacks (cheap, player-visible, but the enchant stays
and the item looks half-supported); (c) overwrite behaviour only — `hurt-entity` can
already replace the damage number, so rune balance can *account for* enchants without
removing them. None of these removes the enchant, hence the `mod API:` proposal below.

### 7. Fallback if none of this works — what it costs

If the official 0.2 API turns out to have **no** per-stack bytes, two fallbacks exist.
Both were evaluated against the fork's primitives, neither was built.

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
1 MiB per mod (fork, `horizon.wit:956-973`). 40 players × 41 slots × ~24 bytes of
rune payload ≈ 40 KiB — fits one key, let alone 256. The costs are correctness, not
capacity: an item is identifiable only by (item id + components + count), so two
identical rune-less swords are indistinguishable and swap identities freely;
anything the server cannot see — villager trading, death drops picked up by others,
chests while offline, merges/splits — silently detaches or clones the data; and only
online players' inventories are visible (`inventory-tick`), never chests, the ground,
or other players' hands except through the same lens. Every edge needs reconciliation
code and still dupes. Verdict: workable for an MVP if per-stack bytes are missing,
but a permanent source of dupe-class bugs; prefer pushing for the API.

**Fallback for tooltips specifically** (if bytes exist but name/lore-from-data does not):
show the engraving in the rune-table menu (`MenuItem::named` lore), in chat feedback,
and on the client-half `ui` screen via `network` — no inventory tooltip. Cost: UX only.

## Anything missing from the Horizon mod API

Proposed upstream issue titles (all `mod API:`-prefixed, per project convention).
Justification: fork snapshot b98aa12 has none of these; official 0.2 docs neither
confirm nor deny them (book unreachable).

1. `mod API: per-item custom data on stacks (rune slots, engraved runes)` — the
   `item-hooks`-style bytes-on-stack (`stack`/`set-data`, namespaced component key,
   saved/synced with the stack) if 0.2 lacks it. This spike's top dependency.
2. `mod API: tooltip (name/lore) lines contributed from a mod's per-stack data` —
   read-only enrichment of the item tooltip from the same bytes (the fork's "Not yet:
   the item's name or lore from its data").
3. `mod API: hooks to observe/veto crafting, anvil, grindstone and enchanting-table
   outcomes, and to remove enchantments` — needed for "runes replace enchantments".
4. `mod API: whole-stack write (or vanilla-component edit) for a claimed player-held
   stack` — lets a rune table strip/convert enchants in place instead of refusing them.
5. `mod API: client-side read access to the calling mod's own bytes on held/worn
   stacks` — lets the client half render rune effects/tooltips without a `network`
   round-trip per stack per tick.

## Limits to carry into the design

- Rune gear never stacks (count-1 rule) — fine for weapons/armour, rules out
  stackable rune charms carrying per-stack data (make charms unstackable or key them
  differently).
- 4 KiB is generous: an 8-slot rune payload (version + 8 × (element, tier)) is
  under 20 bytes; even JSON-ish encodings fit hundreds of times over.
- Only online players' held/worn stacks are visible, at 512 stacks per tick
  round-robin — rune effects that must apply in combat already have dedicated hooks
  (`hurt-entity`, `hurt`); do not poll `inventory-tick` for combat timing.
- The ender chest, shulker boxes and item frames were not individually verified;
  they share the codec, but re-verify on the official API before relying on them.
- API-version risk stands: everything fork-side is "Likely" until the 0.2 book or
  rustdoc is readable. If 0.2 contradicts the fork, this spike's fallbacks apply.

## Files

- `docs/spikes/02-item-data.md` (this file)
- `docs/spikes/02-item-data/rune-data.rs` — dependency-free sketch of the rune payload
  encoding both mods (`rpg_runes` canonical writer; `rpg_weapons`/`rpg_armor` readers)
  would share: version byte, slot count, (element, tier) pairs, 8 slots max, hard size
  cap. Compiled and tested standalone: `rustc --test rune-data.rs` (no game, no SDK).
- `docs/spikes/02-item-data/rune-table-test.toml` — unrunnable sketch of the script
  test that would verify engraving end-to-end in the fork's harness style
  (after `cells/tests/items.toml`); kept as text because the harness is unavailable.

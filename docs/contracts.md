# Cross-mod contracts (DRAFT)

Status: draft from spike 08 (2026-11-29), written from the official docs
pages that are reachable plus a read-only third-party fork snapshot. The
tag contracts below are split in two halves: the data half (tag files,
namespaces, optional dependencies) is documented on the official site; the
code-reader half (reading an item's tags at runtime) is shown only in the
fork snapshot, in its client world, and is unverified officially and for
server mods. Every contract is data first: a reader never imports another
mod, and every read has a documented default for when the partner is
absent. Scales and tag names are proposals for the maintainer to decide.

## Rarity (data half documented, code reader unverified)

Six proposed ids: `common`, `uncommon`, `rare`, `epic`, `legendary`,
`mythic` (`docs/design.md`, six tiers, common green to mythic gold). The
engine's own `rarity` item field has only four values (common to epic), so
RPG rarity is carried by shared convention item tags, one per tier:

- Proposed tag id: `c:rarity_<tier>`, file
  `data/c/tags/item/rarity_<tier>.json` in the owning mod, vanilla tag
  format (`{ "values": [...] }`). This deviates from
  `docs/architecture.md`, which sketches `rpg:rarity/rare`: a shared `rpg`
  namespace is impossible under the own-namespace rule (two mods that are
  on may not own one namespace; the official Content mods page keeps the
  first and logs the clash). Proposed maintainer decision: change the
  architecture sketch to the `c:rarity_<tier>` tags.
- Any mod that adds items (weapons, armour, loot) ships its own copy of
  each tag file listing its item ids; the game merges all copies in load
  order. No mod writes another mod's files.
- Readers map an item to the highest tier whose tag contains it; an item
  in no rarity tag reads as `common`. Unknown tier names are ignored, so
  a newer writer never breaks an older reader.
- `"replace": true` is forbidden on the shared `c:rarity_*` tags: it
  would wipe every other mod's entries.

Code-reader status: the only runtime tag read found is the fork's
capability `recipes` (`items()`, "every item in the registry's order,
with ... its tags"), which belongs to the fork's client world only
(`horizon-ui-mod`, WIT `horizon.wit:1926`; game side `recipes-host`,
`:1951`). No server interface in the fork WIT exposes item tags, and the
official docs say nothing about reading tags from code. Server-side
rarity reads are therefore unverified.

Fallbacks: a client reader uses the fork-shown `items()` shape once the
official equivalent exists; a server reader asks the owning mod over the
bus ("which tier is this item", answered from the owner's own data), or
declares the tier in its own data files. With no partner installed, the
reader treats every foreign item as `common`.

## Element (data half documented, code reader unverified)

Proposed element ids: `earth`, `water`, `fire`, `blood`, `sun`, `void`, …
(open list; `docs/design.md` names the runic elements). The id itself is
the contract: tag paths, channel names and lang keys all spell the same
id.

- Proposed item tags: `c:element_<id>`
  (`data/c/tags/item/element_<id>.json`) marking which items (runes,
  weapons, armour) carry or channel an element. Same merge and
  no-`"replace"` rules as rarity.
- An entity or skill carrying an element uses the bare id string in its
  own data files under its own namespace.
- Readers ignore unknown element ids (no effect, no crash). New elements
  are added by shipping a new tag, never by editing another mod's files.

Code-reader status: same as rarity — fork client-world only, unverified
for server mods and officially. Same fallbacks: bus query to the owner,
own-data declaration, and element-less behaviour (base damage and
effects) with no partner installed.

## Region strength (message query, needs the official bus)

`rpg_regions` owns a proposed numeric strength for every block column
(proposal: `0` at spawn, vanilla-like, to `100`, rising with distance
from spawn and with corruption; the scale is the maintainer's decision).
Consumers (`rpg_loot`, `rpg_mobs`, `rpg_dungeons`) need it at runtime, and
tags cannot carry a per-position number, so this contract is a
request/response pair on the inter-mod message bus:

- The consumer finds the provider with the named-API probe and sends
  requests with `send-to` (directed at the provider, never published):
  channel `rpg_regions/strength/request`, 12 bytes little-endian:
  `req_id: u32` (consumer-chosen, echoed back), `x: i32`, `z: i32`
  (block coordinates).
- The provider answers with `send-to` back to the requester: channel
  `rpg_regions/strength/answer`, 14 bytes: `req_id: u32`, `x: i32`,
  `z: i32` (echoed), `strength: u16` in `0..=100`. The consumer matches
  answers to requests on `req_id` and ignores unknown ids (late answers)
  and out-of-range strengths. Anything else is ignored: messages are
  untrusted bytes.
- Budget: the fork caps each mod at 64 messages (256 KiB) per call and
  64 messages (512 KiB) per tick (`docs/mods.md:1401-1405`), so strength
  is queried on events (a kill, a loot roll, a spawn decision), at most
  8 outstanding requests per consumer per tick, and answers are cached
  per column. Per-tick per-entity polling is forbidden by this contract.
- A request unanswered after 5 seconds uses the default below; the
  consumer re-sends unanswered requests at most once per second.
- Bus status: shown only in the fork snapshot (`inter-mod` publish /
  send-to with same-tick delivery, untrusted bytes). Do not build on it
  until the official `0.2` equivalent is documented; the proposed
  upstream issue is `mod API: document the 0.2 equivalent of "call
  another mod"`.

Fallback when `rpg_regions` is absent (or the bus has no official form
yet): each consumer documents its own distance-based default in its
README (proposal: `0` at spawn rising linearly to a cap) — vanilla-like
difficulty near spawn, no crash and no progression block far from it.

## What this cannot do

- Runtime presence checks (architecture rule 2, "code checks at runtime
  that the other mod is present") have no documented official mechanism;
  only the fork's named-API probe exists. Optional integrations probe
  and re-probe; they never gate loading on another mod.
- The bus is server-only in the fork ("client mods on the bus ... Not
  yet", `docs/mods.md:1427`), so client-side consumers (effects,
  skill-bar UI) cannot use the region-strength query; they use tags,
  own data, or their own half's `network` messages.
- Per-stack data (engraved runes, charge) is readable only by the
  claiming mod (fork `docs/mods.md:1143`, "keeps bytes of its own on
  each stack"), and tags are type-level only. "Which runes are on this
  stack" and per-instance rarity cannot cross mods through these
  contracts; an effects mod queries the rune owner over the bus.
- Custom registries are not synced to vanilla clients (fork
  `docs/mods.md:1356`): tags and items matter only where the `.hmod` is
  installed; a vanilla client sees nothing of them.
- Load order beyond "providers start first" is not controllable: the
  fork has no before/after annotation and no optional requirement, and
  the official ordering for `optional = true` dependencies is in the
  unreachable book. Consumers assume no order.

## Versioning and ownership

- Each contract has the version of this file. Writers add ids and tags;
  they never rename or renumber existing ones.
- Namespaces follow the mod rules: a mod writes files only under its own
  id (plus the shared `c` tags above); tag and channel names are
  lowercase `a-z0-9_` with `/` separators.
- A contract change that breaks old readers ships a new tag or channel
  name; the old one stays for one milestone with a deprecation note here.

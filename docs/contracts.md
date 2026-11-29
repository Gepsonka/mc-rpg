# Cross-mod contracts (DRAFT)

Status: draft from spike 08 (2026-11-29), written from the official docs
pages that are reachable plus a read-only third-party fork snapshot. The
tag-based contracts (rarity, element) rest on officially documented
content-mod behaviour; the message-based contract (region strength) waits
for the official `0.2` equivalent of the fork's message bus and is marked
accordingly. Every contract is data first: a reader never imports another
mod, and every read has a documented default for when the partner is
absent.

## Rarity (tags, works on the official API today)

Six ids: `common`, `uncommon`, `rare`, `epic`, `legendary`, `mythic`
(`docs/design.md`, six tiers, common green to mythic gold). The engine's
own `rarity` item field has only four values (common to epic), so RPG
rarity is carried by shared convention item tags, one per tier:

- Tag id: `c:rarity_<tier>`, file `data/c/tags/item/rarity_<tier>.json`
  in the owning mod, vanilla tag format (`{ "values": [...] }`).
- Any mod that adds items (weapons, armour, loot) lists its item ids in
  the matching tag. Two mods never write the same file; tag files merge.
- Readers map an item to the highest tier whose tag contains it; an item
  in no rarity tag reads as `common`. Unknown tier names are ignored, so
  a newer writer never breaks an older reader.

Fallback when no partner is installed: the reader treats every item as
`common` except items it owns itself.

## Element (ids plus tags, works on the official API today)

Element ids: `earth`, `water`, `fire`, `blood`, `sun`, `void`, … (open
list; `docs/design.md` names the runic elements). The id itself is the
contract: channels, tag paths and lang keys all spell the same id.

- Item tags: `c:element_<id>` (`data/c/tags/item/element_<id>.json`)
  mark which items (runes, weapons, armour) carry or channel an element.
- An entity or skill carrying an element uses the bare id string in its
  own data files under its own namespace.
- Readers accept unknown element ids by ignoring them (no effect, no
  crash). New elements are added by shipping a new tag, never by editing
  another mod's files.

Fallback when no partner is installed: items and skills behave as
element-less (base damage and effects only).

## Region strength (message query, needs the official bus)

`rpg_regions` owns a numeric strength for every block column: `0` (spawn,
vanilla-like) to `100`, rising with distance from spawn and with
corruption. Consumers (`rpg_loot`, `rpg_mobs`, `rpg_dungeons`) need it at
runtime, and tags cannot carry a per-position number, so this contract is
a request/response pair on the inter-mod message bus:

- Request channel `rpg_regions/strength/request`, 8 bytes little-endian:
  `x: i32`, `z: i32` (block coordinates).
- Answer channel `rpg_regions/strength/answer`, 2 bytes: `strength: u16`
  in `0..=100`. Anything else (short, long, out of range) is ignored.
- The consumer re-sends unanswered requests at most once per second and
  caches the last answer per region; a request unanswered after 5 seconds
  uses the default below.
- Bus status: shown only in the fork snapshot (`inter-mod` publish /
  send-to with same-tick delivery, untrusted bytes, per-call and per-tick
  caps). Do not build on it until the official `0.2` equivalent is
  documented; the proposed upstream issue is `mod API: document the 0.2
  equivalent of "call another mod"`.

Fallback when `rpg_regions` is absent (or the bus has no official form
yet): strength `0` at spawn, rising linearly with distance to a cap that
each consumer documents in its README — vanilla-like difficulty near
spawn, no crash and no progression block far from it.

## Versioning and ownership

- Each contract has the version of this file. Writers add ids and tags;
  they never rename or renumber existing ones.
- Namespaces follow the mod rules: a mod writes files only under its own
  id (plus the shared `c` tags above); tag and channel names are
  lowercase `a-z0-9_` with `/` separators.
- A contract change that breaks old readers ships a new tag or channel
  name; the old one stays for one milestone with a deprecation note here.

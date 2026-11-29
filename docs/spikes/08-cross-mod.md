# Spike 08: Cross-mod calls and contracts

Date: 2026-11-29. Sources: the official docs site (playhorizon.dev/docs,
API `0.2`, `mod_api::Hooks`) and a local read-only clone of a third-party
fork snapshot (b98aa12, 2026-10-29, WIT package `horizon:mods@0.1.0`).
Nothing from the fork was built, run, installed or executed: all fork
statements below are read, not run. The fork's API (`api = "0.3"`,
capability `inter-mod`) and the current official API (`api = "0.2"`,
`mod_api::Hooks`) differ; a fork-only finding is at best **Likely** and is
labelled as such. Small unbuilt, unchecked sketches live in `08-cross-mod/`.

The official modding book (`github.com/horizon-rust/horizon`, which holds
the `horizon-mod-api` rustdoc) still returns HTTP 404 (checked 2026-11-29
with `curl -sI`: `HTTP/1.1 404 Not Found`). The docs site links it for
every cross-mod detail, so those details could not be checked officially.

## Verdicts

| # | Question | Verdict |
|---|---|---|
| 1 | How does "call another mod" work | **Partly** |
| 2 | Runtime detection of another mod and its version | **Partly** |
| 3 | Item tags and namespaced ids as the rarity and element contracts | **Partly** |
| 4 | Load order and running before/after another mod | **Partly** |
| 5 | First draft of `docs/contracts.md` | **Yes** |

### 1. Partly — how does "call another mod" work: calls, events, tags?

Official docs: the Mod code page has a "You want to" table with a
"Call another mod" row pointing at the book page "Dependencies between
mods" (`docs/modding/src/concepts/dependencies.md`), and a "Run before or
after other mods, or cancel an event" row pointing at "Writing hooks".
Both targets live in the unreachable repository, so the official mechanism
is silent beyond the pointer.

Fork: there are no direct function calls between mods and no shared
events. Server mods exchange **byte messages on named channels** through a
`inter-mod` bus (read, not run):
`crates/horizon-mod-sdk/wit/horizon.wit:1582` ("Messages are bytes on a
channel, the mods' own names and format"), `docs/mods.md:1362` ("Library
mods and messages between mods"). A mod publishes to subscribers
(`publish`), sends to one running mod (`send-to`), subscribes to channels
(`subscribe`), and hears messages in an `inter-mod-events.message` callback
with the sender's id (`horizon.wit:1622`, message at `:1625`). Limits are fixed: channels match
`[a-z0-9_./-]{1,64}` (at most 16 per mod), messages up to 30,000 bytes, 64
messages (256 KiB) per call (`docs/mods.md:1401`); delivery happens at the end of the server's
tick in rounds, so a request and its answer fit one tick, four hops deep
(`docs/mods.md:1405`). Nothing crosses the network: "a vanilla client and
a vanilla server see nothing of it" (`docs/mods.md:1362`). The fork states
what does **not** exist yet: a typed import of another mod's interface and
a synchronous call (`docs/mods.md:1424`, "Not yet"), and client mods are not
on the bus (`docs/mods.md:1427`). Messages are
**untrusted bytes**: "A mod must not trust what another mod sends ...
check every message" (`docs/mods.md:1411`).

The two-mod sketch in `08-cross-mod/` follows the fork's `spin-lib` /
`spin-bell` pair (`crates/horizon-mod-sdk/examples/spin-lib`,
`spin-bell`, read, not run): a library exposes a named API and answers on
a channel; the consumer finds it with the `providers()` probe, sends a
directed request, and matches the answer. The sketch is rewritten for the
RPG case (region strength query) and holds only a byte codec, provider
and consumer pseudocode, and official-format manifests; it is unbuilt and
unchecked against either API, and the manifests deliberately declare no
fork-only keys.

Fallback: because no synchronous call exists even in the fork, all RPG
integrations use request/response message pairs with a timeout and a
documented default (see `docs/contracts.md`), plus data-first item tags
(Q3) that need no live partner at all.

### 2. Partly — can a mod detect at runtime that another mod is installed, and which version?

Official docs: the Manifest page documents the load-time gate only
(`[dependencies]`, `optional = true`; a missing required mod, a version
mismatch or a cycle stops loading with the reason). No runtime query for
"is mod X installed, which version" appears on any reachable docs page;
the book page that might document one is unreachable.

Fork: a mod exposes a named API at a version (`expose(name, version)`,
checked against its manifest `provides`) and any mod lists the running
providers with their ids and versions (`providers(name) ->
list<provider{mod-id, version}>`, `horizon.wit:1603`). The version gate is
same-name, same-major, at-least-the-asked-version (`serves`,
`crates/horizon-mods/src/manifest.rs:586`; e.g. `spin-lib@1` accepts any
`1.x`, `2` never serves `1`). `send-to` to a mod that is not running, or
to one without the message export, is an error (`horizon.wit:1614`), so a
failed send also signals absence. Limits: `providers` only finds mods that
chose to expose a named API — there is no general "list all running mods"
query in the WIT (`horizon.wit:1582-1640`), and a need whose provider is
off keeps the needing mod off with "needs ...; no turned-on mod provides
it" (`crates/horizon-mods/src/inter_mod.rs:230`).

Fallback: every RPG integration probes with the named-API equivalent
(`providers("rpg-regions")` style) at startup and on a timer, caches the
highest compatible version, and uses the documented no-partner default
when the list is empty. Presence is never assumed from the manifest alone.

### 3. Partly — do item tags and namespaced ids work as the rarity and element contracts in `docs/architecture.md`?

Official docs: the Content mods page documents the full data vehicle.
Tags: a mod's own tags under `data/<id>/tags/`, additions to vanilla tags
under `data/minecraft/tags/` and to the shared convention tags under
`data/c/tags/`, merged "as a data pack does" (`"replace": true` drops what
came before, and the log says so). Namespaces: files live under the mod
id; two mods that are on cannot own the same namespace ("the game keeps
the first and logs the clash"). Item files accept only a fixed key set
(template, stack size, rarity); unknown keys are refused and the mod stays
off. The engine rarity field has exactly four values, `common` to `epic`
(fork `crates/horizon-mods/src/content.rs:106`, `Rarity::{Common,
Uncommon, Rare, Epic}`; the official docs describe the same four-name
colouring), so the six RPG tiers (common to mythic, `docs/design.md:60`)
cannot ride the `rarity` field and must be tags, as `docs/architecture.md`
already says.

Fork: the only runtime tag read found lives in capability `recipes`,
which offers `items()`, "every item in the registry's order, with ... its
tags" (`docs/mods.md:94`; record `item{tags: list<string>}` at
`docs/api/mods-reference.md:671`) — but `recipes` belongs to the fork's
client world only (`world horizon-ui-mod` imports it at
`horizon.wit:1926`; game side `recipes-host` at `:1951`). No server
interface in `horizon.wit` exposes item tags (`tags` appears only at
`:518` inside `recipes` and in the machine-recipes prose at `:849`), and
the named RPG consumers (`rpg_loot`, `rpg_runes`, `rpg_mobs`) are server
mods. Tag files merge across mods in load order, unknown ids in a tag
entry are dropped while the rest of the tag still loads, and `data/c/tags/`
is the shared convention namespace (`docs/mods.md:412-446`). Per-stack
bytes are per-mod (only the claiming mod reads its own bytes:
`docs/mods.md:1143`, "keeps bytes of its own on each stack"), so
cross-mod state must not hide in another mod's item bytes — consistent
with the tag-based contract, without making tags carry instances (see
the region-strength and per-stack limits in `docs/contracts.md`).

What keeps this at Partly rather than Yes: the data half (tag files,
merge, namespaces) is documented on the official pages, but the code
reader is shown only in the fork's client world — server-side tag reads
are unverified officially and in the fork. The `docs/contracts.md` draft
therefore makes every tag read total (unknown or absent maps to a
default) and pairs it with a test that fails when the writer's tag files
drift. Fallback for a server reader: ask the owning mod over the bus
("which tier is this item", answered from the owner's own data), or
declare the tier in the reader's own data files.

### 4. Partly — what is the load order and how can a mod run before or after another?

Official docs: the Manifest page says the book's "Dependencies between
mods" page "covers sides and load order"; the Mod code page promises "Run
before or after other mods, or cancel an event" via "Writing hooks". Both
targets are in the unreachable repository, so the official ordering
controls could not be checked.

Fork (read, not run): with `requires`, providers start before the mods
that need them ("a library's `init` exposes its API before the consumer
asks for it"), because `init` of an earlier-started mod runs first; with
no `requires`, start order is the mods' path order
(`crates/horizon-mods/src/inter_mod.rs:230`, `docs/mods.md:1381`). A need
unmet by any turned-on mod keeps the mod off with a reason; a circle of
`requires` keeps the whole circle off. There is no `before`/`after`
annotation besides `requires`, no priority number, and no optional
requirement (`inter_mod.rs:230-300`): in the fork, `requires` is a hard
gate — an unmet need keeps the mod off with "needs ...; no turned-on mod
provides it", and the fork's own consumer "alone stays off with its
reason" (`docs/mods.md:1420`). The fork manifest uses `provides`/`requires`
API-name entries, which differ from the official `api = "0.2"`
`[dependencies]` mod-id entries — the two schemes were not reconciled.

Fallback: `requires` (or any hard dependency) is never used for optional
RPG integrations — it would keep the mod off alone and break the
standalone rule (`docs/architecture.md`, rule 1). Ordering for optional
partners does not exist in the fork, and the official ordering for
`optional = true` dependencies sits in the unreachable book, so
consumers assume no start order at all: they probe `providers()` at
startup, re-probe on a timer for partners that appear late, and every
cross-mod read has a default.

### 5. Yes — first draft of `docs/contracts.md` (rarity, element, region strength) from what works

Official docs: the Content mods page documents tag files, tag merging,
the shared `c` convention namespace, the own-namespace rule and optional
dependencies — the data halves of the rarity and element contracts. No
reachable official page documents runtime tag reads or the message bus.
Fork: the only runtime tag read is client-world-only (`horizon-ui-mod`,
`horizon.wit:1926`), and the bus (`inter-mod`, `docs/mods.md:1362-1427)
is server-only with no typed or synchronous calls.

Done in this spike: `docs/contracts.md` now holds a draft contract for
rarity (item tags), element (element ids plus item tags) and region
strength (directed request/response pair with echoed coordinates, a
request id, a per-tick budget and defaults). Every entry says which half
is documented on the official `0.2` API (tag files, namespaces, optional
dependencies) and which half is fork-only and unverified (tag reading
from code, the message bus), plus a "What this cannot do" section, so
nothing in the draft is claimed to work today that was only read in the
fork.

## Test plan (for later, once `cargo horizon-mod` is installable)

The sketch in `08-cross-mod/` is a codec plus pseudocode, not a buildable
pair, so each step below runs on real toy mods built from it.

1. Build both toy mods with `cargo horizon-mod build`; both `.hmod`
   files are produced with no errors. Pass: exit 0 for each; fail: any
   refusal (e.g. unknown manifest key).
2. Load both mods together in a test game; the consumer logs the
   provider's id and version on startup (read back from the `providers()`
   probe, never assumed). Pass: the logged version equals the provider
   manifest's version; fail: absent or mismatched.
3. Send one directed request per tick for 100 ticks; match answers to
   requests by `req_id` and count same-tick answers. Pass: >= 99 answers
   arrive the same tick, each echoing its `x`, `z` and `req_id`; fail:
   any crash on malformed bytes (inject a 1-byte message and one with an
   unknown `req_id`, and expect both to be ignored, not crash).
4. Remove the provider and restart with only the consumer. Pass: the
   consumer loads and every query returns the documented default; fail:
   the consumer stays off or errors.
5. Reverse the install order / rename the files so paths sort differently;
   repeat step 2. Pass: the consumer still finds the provider through
   re-probing with no ordering assumption; fail: order-dependent
   startup failure.
6. Add a content mod whose item joins the consumer's rarity tag; read the
   tag in game. Pass: the item is recognised at the tagged tier; fail: it
   is invisible to the reader.
7. Burst 200 requests in one tick from the consumer. Pass: the bus caps
   engage (at most 64 messages per call/tick are delivered) with no
   crash and no stuck state; the overflow waits for later ticks; fail:
   any error, drop without retry, or consumer crash.

## Anything missing from the Horizon mod API

Proposed upstream issue titles (all start with `mod API:`, per the docs):

- `mod API: document the 0.2 equivalent of "call another mod"` — the Mod
  code page points at a book page in the unreachable repository; the
  `mod_api::Hooks` inter-mod surface (if any) needs a reachable reference.
- `mod API: runtime query for installed mods and versions` — optional
  dependencies need a runtime presence/version check to degrade gracefully;
  the Manifest page only documents the load-time gate.
- `mod API: hook ordering (before/after) without the book` — the Mod code
  page promises ordering controls that only exist in the unreachable
  "Writing hooks" page.
- `mod API: reading item tags at runtime` — the data vehicle (tags) is
  documented for content mods, but no reachable page says how code reads
  an item's tags.

## Where this conflicts with the project docs

- `docs/design.md:60` already records that the engine has four rarities
  and the project colours its own six; this spike confirms the mechanism
  (tags, not the `rarity` field). Region strength tiers rising with
  distance from spawn (`docs/design.md:164`) fit the numeric
  strength-value query in the contracts draft; the exact scale is the
  maintainer's decision.
- `docs/architecture.md` rule 2 ("the code checks at runtime that the
  other mod is present") has no documented official mechanism: the only
  probe found is the fork's `providers()` call. Optional integrations
  can probe and re-probe, but the runtime check the rule assumes is
  unverified officially.
- `docs/architecture.md` sketches the rarity tag as `rpg:rarity/rare`,
  but a shared `rpg` namespace is impossible under the own-namespace
  rule (two mods that are on may not own one namespace; the official
  Content mods page keeps the first and logs the clash). The contracts
  draft proposes `c:rarity_<tier>` instead. Proposed maintainer
  decision: update the architecture sketch to the `c:rarity_<tier>`
  tags.
- The contracts' region-strength query is server-only (the fork keeps
  client mods off the bus, `docs/mods.md:1427`), so client-side
  consumers such as effects and skill-bar UI need tags, own data, or
  their own half's `network` messages instead.
- Per-stack data (engraved runes, charge) is readable only by the
  claiming mod (fork `docs/mods.md:1143`), and tags describe item types,
  not instances: "which runes are on this stack" cannot cross mods
  through these contracts, so an effects mod queries the rune owner over
  the bus.
- Tags and items matter only where the `.hmod` is installed: custom
  registries are not synced to vanilla clients (fork
  `docs/mods.md:1356`), so a vanilla client sees nothing of them.

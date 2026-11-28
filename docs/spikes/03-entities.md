# Spike 03: Custom entities — models, AI and attributes

Date: 2026-11-28 (research only; nothing built, run or installed).
Scope: what `rpg_mobs`, `rpg_bosses` and `rpg_npcs` can do about brand-new
mobs, bosses and NPCs. No feature code was added under `mods/`.

## Sources and how to read the verdicts

Two sources disagree on the shape of the API, so every finding below is
labelled:

- **fork (snapshot `b98aa12`, 2026-10-29, WIT `horizon:mods@0.1.0`)** — a
  third-party copy of Horizon, read-only. It proves what the engine *can*
  do (a working `entities` capability with an example mod and passing test
  scripts), not what the current official API offers.
- **official docs (playhorizon.dev, API `0.2`, `mod_api::Hooks`)** — the
  current documented API. Its detail lives in the modding book in
  `horizon-rust/horizon`, which still returns **HTTP 404** (re-checked
  2026-11-28, `curl -sI`), so anything beyond the docs-site pages is
  **Could not verify**.

Where they disagree, the fork is newer in *capability* (server mods,
`entities`, `displays`) but older in *date* and different in *shape*
(WIT worlds vs `mod_api::Hooks` + Parts). A fork-only finding is at best
**Likely**: present in the fork snapshot, not confirmed against the
official 0.2 API.

## Verdicts

### 1. Can a code or content mod register a new entity type? — No (fork); Could not verify (official)

**Fork: No.** A server mod spawns only vanilla kinds. `spawn-options.kind`
is "a vanilla mob: `minecraft:zombie`, or just `zombie`" and "an error for
an unknown kind" (`docs/api/mods-reference.md:1365-1410`, "Mobs of the mod"
in `docs/mods.md:1255-1319`). There is no registry hook, no entity JSON
format, and no `entity` entry in the content-mod fence (content is
blocks/items/tags/recipes/loot/models/textures/structures only —
`docs/mods.md:395-446`). `docs/modpacks.md:177` schedules "Entities: types,
attributes, AI goals and brains, spawning" for API **0.5**, i.e. not built
even in the fork. Verified by: fork WIT
(`crates/horizon-mod-sdk/wit/horizon.wit:1426-1486`), the reference
(`docs/api/mods-reference.md:1369`), and the working example
(`crates/horizon-mod-sdk/examples/cells/tests/entities.toml`, `/sentinel`
spawns `minecraft:iron_golem` under the mod's own tag `sentinel`).

**Official docs: Could not verify either way.** The content-mods page
documents blocks and items only — no entity declaration format. It does
list "entity types" among the things a mismatched client is refused for
(multiplayer section, content-mods page), and links that sentence to the
book's `docs/modpacks.md#registries-02-data-driven-blocks-items-and-mob-effects`.
That anchor ("mob effects", not "entity types") lives in the unreachable
repo, so it is unclear whether 0.2 content mods declare status-effect types,
entity types, or whether the sentence is forward-looking. The mod-code page
says "Give your own blocks, items or **entities** behaviour" via **Parts**
(`concepts/parts.md`, unreachable) — taking over the behaviour of an
existing entity is plausible in the official API, but registering a new
type is not documented anywhere reachable.

**Fallback:** every custom mob is a *marked* vanilla mob (see Q7). The mark
(`horizon_mod:<id>`, `horizon_tag:<tag>` in the mob's saved data) persists
in the world save, so the mod re-finds its mobs after a restart; a mod
that is turned off leaves its mobs standing as plain mobs
(`docs/mods.md:1288-1319`).

### 2. Own model, textures and animations in the blocky style? — No; Partly via display overlays (fork)

**Fork: No custom entity models.** "Not yet. Free model files
(Blockbench/GeckoLib): a display is a block, an item or text"
(`docs/mods.md:993`). Custom renderers / animated models are scheduled for
API 0.5 as "data models (Bedrock geometry + animations), plus a budgeted
draw-list interface" (`docs/modpacks.md:178`).

**Fork: Partly — the sanctioned workaround is `invisible` + displays.**
`spawn-options` has `invisible` ("its model is hidden: display models stand
in") and `displays` puts "a block's model, an item's model or floating
text" on vanilla display entities (`block_display`, `item_display`,
`text_display`) that can `ride` the mod's mob (up to 16 per mob), moved
smoothly with client-side interpolation (`docs/api/mods-reference.md:1051-1088`;
`docs/mods.md:985-993`). The `cells` example's sentinel carries a spinning
nether-star item display over its head
(`crates/horizon-mod-sdk/examples/cells/src/lib.rs:312-320`,
`entity_tick` re-shows and re-rides stars after restarts at `:1363-1384`).
Consequences for the art style: an `item_display` can show a **content-mod
item with a custom blocky model and texture**, so the visible part of a
"new mob" can be 100% our pixels — but it is a rigid prop, not a rigged
body. Animation is limited to per-tick `teleport`/`push` steering plus the
client interpolating display transforms (up to 59 ticks per `move`); there
are no skeletal/frame animations and no per-limb control.

**Official docs: Could not verify.** Content mods carry models/textures for
blocks and items (confirmed, content-mods page), which is exactly what the
display fallback consumes — but whether the official 0.2 API exposes
`invisible` mobs and ridable displays is behind the 404.

### 3. Custom AI (goals, pathfinding, attack patterns, phases) and custom attributes? — Partly (steering, no goals); attributes No except health

**Fork: no AI-goals API and no pathfinding API.** "Not yet … the mod's own
AI goals (it moves a mob with `teleport` and `push` each tick)"
(`docs/mods.md:1314-1319`). Two steering modes exist
(`docs/mods.md:1255-1319`, reference `:1369-1410`):

- **AI on (default):** the mob keeps its full vanilla AI — pathfinding,
  targeting, melee/ranged attacks of its kind. Customisation is by *choice
  of kind* (a shulker's cover, a ghast's fireballs, a vex's phasing are all
  "AI" you get for free) plus the hooks below.
- **AI off (`no_ai`):** "no goals and no movement of its own: the mod moves
  it" via `teleport` (exact placement) and `push` (velocity) from the
  per-tick `entity_tick` hook (up to 512 mobs/tick). The mod implements
  movement itself; it can query the world (`get-block`, `get-biome`,
  `players.online()` with positions) but there is no pathfinder to call —
  scripted/boss-arena movement is easy, free-roaming pursuit is real work.

**Attack patterns and phases: Partly, assembled by hand.** `entity_hurt`
lets the mod scale or cancel a **player's** blow (0 to 4×, 0 cancels;
`docs/api/mods-reference.md:1418-1432`, example divisor at
`cells/src/lib.rs:185-187,1386-1397`). `entity_died`/`entity_removed` mark
phase transitions, `set-health` drives them, `effects` sells them
(particles/sounds, below). Limits: "Hooks for damage that is not a
player's blow (fire, a fall, another mob's attack)" are **not** delivered
(`docs/mods.md:1314`), so a boss cannot react to skeleton arrows or lava;
ranged-player kills are not even reported as kills
(`game-events`: "Melee blows only", reference `:1543-1567`).

**Attributes: No, except health at spawn.** The only stat on
`spawn-options` is `health: option<f32>` (default: the kind's full health);
the entity record exposes `health`/`max-health` read-only
(`horizon.wit:1426-1465`). No speed, damage, armour, knockback-resistance
or scale knobs. Damage tuning is one-sided: the `entity_hurt` divisor (and
`item-hooks.hurt_entity` on the weapon side). The necromancer's "tougher
minions later" is implementable as spawn-health + hurt divisor per tag;
"faster minions" is not (beyond picking a fast kind or `push`-boosting).

**Official docs: Could not verify.** Parts ("give your own entities
behaviour") may cover some of this; the chapter is unreachable.

### 4. Natural spawning and summoning? — No rules; manual spawning Likely; summoning Likely with one restriction

**Fork: no natural-spawn rules.** Nothing in `entities` hooks spawns by
biome/region/structure; `game-events` explicitly lists "mob spawns and
despawns" under **Not yet** (`docs/mods.md:794`). A spawner block in a
structure still spawns its (vanilla) mob — the port pipeline even rewrites
them (`horizon:spawner_mobs`, `docs/modpacks.md:487-498`) — so dungeons can
use vanilla spawners, but only for vanilla mobs.

**Manual region spawning: Likely (unverified in game).** All pieces exist:
per-tick hook + online-player positions + `get-biome` + `spawn`, capped at
1024 mobs per mod and 32 spawns per call
(`docs/mods.md:1279-1288`). So `rpg_regions` strength tiers can drive a
spawn director (biome-appropriate kind, spawn-health scaled by distance).
Cost: every candidate position needs a loaded chunk, and `spawn` fails
"where the game can't take it". Mob cap and despawn behaviour are vanilla
(a despawned mod mob fires `removed`, reference `:1418-1432`).

**Summoning (necromancer minions, boss summoning): Likely.** `spawn` works
from "commands, ticks, joins, menu clicks, block events"
(`docs/mods.md:1283-1288`) and returns the entity id at once, so a
right-click summon or a boss add-phase is straightforward. Restriction: no
spawning "in the hooks the game runs mid-tick (`entity_hurt` and the item
hooks' blows)". Item `used`/`used-on-block` are heard "at the tick's end"
(`docs/mods.md:1138-1195`), i.e. *not* mid-tick, so a necromancer staff
that summons on right-click should be allowed — but this combination was
not exercised by any example and needs an in-game test.

**Official docs: Could not verify** (spawn hooks are not on any reachable
page; data-pack worldgen is explicitly "not applied from data packs yet",
mods page).

### 5. Sync to clients; what do vanilla clients see? — Likely fine, because everything is vanilla packets

**Fork: Likely.** Server mods "use only vanilla messages, so any client,
vanilla or Horizon, can join" (`docs/mods.md:1500-1512`). Concretely: a mod
mob *is* a vanilla mob on the wire (hitbox, movement, vanilla damage and
death), so a vanilla client sees it as that kind with the mod's `name` tag
and current health — no client mod needed, nothing to sync. Displays are
vanilla display entities "sent to the players in its dimension (clients
joining later get it too)" (`docs/mods.md:985-993`); particles/sounds are
"the game's own packets, so Horizon and vanilla clients both get them"
(`docs/mods.md:803-850`). Registry sync is the known gap ("a vanilla client
does not see a server mod's blocks", `docs/mods.md:1356`), but it does not
apply here: mobs and displays are entities, not registry content. Two
caveats needing an in-game check: the `invisible` flag's exact look on a
vanilla client (base hidden, nameplate behaviour), and health-bar/name
fidelity for `set-health`-driven phases.

**Official docs:** consistent in spirit — "a mod that runs on both sides
must match the server's" and mismatched content mods are refused on join
(mods page; content-mods multiplayer section) — but the entity-sync path
is Could not verify behind the book.

### 6. Villager-like NPC with dialogue and trade? — Partly (interaction yes, trade via menus, dialogue via chat/screens)

**Fork: Partly.** The test sandbox itself allows `villager` as a mod-mob
kind (`docs/mods.md:289`), and any mob with `takes_use` fires
`entity_used(player, entity)` on right-click ("a right click … reaches
`entity_used` and does nothing else, unless the player is sneaking";
`docs/mods.md:1288-1319`). Dialogue: `players.tell`/`broadcast` (chat) works
everywhere including vanilla clients; richer screens need the client half
(`network` + `ui` widgets) and therefore a Horizon client with the mod
(`docs/mods.md:1196-1253`). Trade: no villager-trade-GUI hook exists, but
`menus` opens **chest menus that vanilla clients see too**
(`minecraft:generic_9x<rows>`, clicks reach `menu-events.clicked`;
reference `:1011-1050`), which is the shop/trade fallback (buy/sell rows,
price checks server-side). So: NPC framework = villager-kind mobs with
`no_ai` (stand still) or vanilla AI, `takes_use`, nameplates, chat dialogue,
chest-menu shops. Not available: the vanilla villager trade GUI, schedules
(pathing between workstations would be hand-steered), and custom dialogue
UI on vanilla clients.

**Official docs: Could not verify** beyond "interaction hooks" existing in
principle (Parts chapter unreachable; custom screens unverified — see spike
05).

### 7. Fallback: how far do re-skinned, re-tuned vanilla mobs go? — Likely far (this is the designed path, not a hack)

The fork's `entities` capability *is* the fallback made official: pick the
closest vanilla body, rename it, set spawn-health, scale player damage
through it, steer or keep its AI, overlay display props, interact on
right-click, announce deaths. The `cells` `/sentinel` example exercises the
whole loop (spawn → scale damage → mend per tick → right-click reply →
death effects) with a sandbox test (`tests/entities.toml`). Honest limits
of the fallback, all fork-verified:

- silhouette, hitbox, sounds and base loot are the kind's (loot "drops as
  vanilla's", reference `:1418-1432`; custom drop tables unverified);
- no custom attributes beyond health-at-spawn and the hurt divisor;
- no reaction to non-player damage; no ranged-kill notices;
- no biome spawn rules, no boss bar (no boss-bar API anywhere in the fork
  WIT/reference — use nameplate + chat + effects instead);
- displays are unsaved (re-show + re-ride after restart, as the example
  does) and capped (1024/mod, 16 riding one mob);
- 1024 mobs per mod, 32 spawns per call, one dimension simulated "for now".

## What this decides for the design

- `rpg_mobs`: no new entity types, models or AI goals. The bestiary is a
  cast of *marked, renamed, re-statted vanilla kinds* with display-model
  props (custom blocky item models from content mods) and per-tick steering
  for special movers. Mob roster per region (design §9, Open) must be picked
  from vanilla kinds.
- `rpg_bosses`: phases (tick + health thresholds), arenas (`set-blocks`),
  summoning (`spawn` adds), scaling with nearby players (`players.online()`)
  are all assemblable. No boss bar — design around nameplates, chat and
  effects (design §10 stays valid, "which boss is where" still Open).
- `rpg_npcs`: villager-kind mobs + right-click + chat dialogue + chest-menu
  shops works on vanilla clients too. Custom dialogue UI stays with spike 05
  (client UI); custom NPC models use the Q2 display fallback.
- The necromancer (design §3/§4) summons via `spawn` on item use
  (tick's-end hook, Likely) — confirm in game; never from inside damage
  hooks.
- Natural spawns need our own spawn director (tick + biome + caps); spawner
  blocks in dungeons stay vanilla-mob-only.

## Proposed upstream issues (`mod API:`)

1. `mod API: register custom entity types with attributes, AI goals and natural spawn rules` — one interface (or data format) covering new types, `generic.*`-style attributes, reusable vanilla goals/pathfinding, and biome/structure spawn rules; without it mobs stay re-skinned vanilla kinds.
2. `mod API: custom entity models and animations (Bedrock geometry / animation controllers)` — the display-overlay workaround cannot do rigged bodies, per-limb animation or custom hitboxes.
3. `mod API: boss bar (and other server-driven boss UI) visible to vanilla clients` — phases need a shared progress display; nameplates + chat are the current fallback.
4. `mod API: damage hooks for non-player sources and ranged kills` — bosses/minions cannot react to mob, arrow, fire or fall damage today (`entity_hurt` is player-melee-only).

## Examples

`03-entities/` (next to this document, never under `mods/`): sketches only,
**not run** — the fork was never built (untrusted, read-only) and the
official toolchain is uninstallable while `horizon-rust/horizon` 404s.

- `README.md` — what each file is and its verification status.
- `sentinel-sketch.rs` — the per-tick steer / hurt-scale / right-click loop
  in the fork's server-mod shape, every call annotated with its fork
  citation. Illustrates Q3–Q6, not compilable here (no SDK).
- `wisp-lantern.json` — a content-mod item (diamond-template pattern from
  the official content-mods page) of the kind an `item_display` would show
  as the visible body of a "new" mob (Q2 fallback).

## Open questions

- Everything under "Could not verify": whether the official 0.2
  `mod_api::Hooks` + Parts already exposes entity behaviour, attachments on
  entities, spawn/summon calls, `invisible` + display riding, and
  interaction hooks — the book (`parts.md`, `attachments.md`,
  `hooks-and-the-host.md`, `writing-hooks.md`) is unreachable.
- Whether "entity types" in the content-mods multiplayer sentence means 0.2
  content mods can declare entity/effect types (the linked
  `modpacks.md#registries-02-data-driven-blocks-items-and-mob-effects`
  section is behind the 404).
- In-game behaviour needing a live test once the toolchain exists: spawn
  from item-use hooks, the `invisible` look on vanilla clients, display
  interpolation fidelity, 1024-mob performance, and despawn rates of
  long-lived NPC mobs.

# Spike 07: Combat, game hooks and multiplayer

Date: 2026-11-29 (revised after review; first version 2026-11-28). Ticket:
issue #7 (`rpg_weapons` damage, `rpg_armor` defence, `rpg_mastery` /
`rpg_reputation` / `rpg_quests` per-player data, `rpg_bosses` bars and
scaling, multiplayer).

## Sources

- **Official docs (playhorizon.dev, API 0.2):** the pages `/docs/mod-code`,
  `/docs/mods`, `/docs/hosting`, `/docs/multiplayer` and `/docs/make-a-mod`
  were fetched with `curl` and read as text on 2026-11-29. The modding book
  and the `horizon-mod-api` rustdoc still cannot be checked: the
  `horizon-rust/horizon` GitHub repo returns **HTTP 404** (re-checked with
  `curl -sI` on 2026-11-29, same as spike 01 on 2026-11-28).
- **Fork (Qwerner88880/horizon-game, snapshot b98aa12 of 2026-10-29, WIT
  package `horizon:mods@0.1.0`, server mods `api = "0.3"`):** read-only
  (`grep -n`, `sed -n` ranges). Nothing from it was built, run, installed
  or executed: fork findings below are **read, not run**. The fork API and
  the official 0.2 API may differ a lot; a fork-only finding is at best
  Likely against the official API and is labelled "fork snapshot only, not
  confirmed for 0.2".
- **Related spikes:** `docs/spikes/02-item-data.md` covers per-stack item
  bytes, `hurt-entity`, `hurt` and `inventory-tick` in depth; this document
  uses its results instead of repeating them.
  `docs/spikes/03-entities.md` covers entity registration, the
  invisible-plus-displays boss recipe and NPC interaction; this document
  uses its results where bosses and interaction are concerned.

## Verdicts

| # | Question | Verdict |
|---|---|---|
| 1 | Which hooks exist (attack, damage, kill, block break, item use, interaction, tick, chat, container open, player join)? | **Partly** |
| 2 | Can damage be modified by weapon data and by armour data? | **Partly** |
| 3 | Per-player persistent data (how, how big, how safe across death and relog)? | **Partly** |
| 4 | Boss bars, summoning entities, scaling by the number of nearby players? | **Partly** |
| 5 | Multiplayer, dedicated server, client/server mod-set match? | **Partly** |
| 6 | How are performance-sensitive hooks (per tick) kept cheap? | **Partly** |

### 1. Partly — Which hooks exist for attack, damage (before and after), kill, block break, item use, entity interaction, tick, chat, container open, and player join?

Official docs: the mod-code page shows the hook shape —
`fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut
PlayerLoggedInEvent<'_>)` — and states "Each method of `Hooks` is one
moment in the game", "The event carries the moment's data. The fields you
may change are writable", with a pieces table naming "a tick, a command, a
block broken" as hook examples, per-moment `ServerHost`/`ClientHost`
handles, and a "Run before or after other mods, or cancel an event" link.
So the official 0.2 API has per-moment hooks with writable event fields
and documented ordering/cancellation. Agreement with the fork: tick,
command and block-broken moments exist in both. Difference: the fork
snapshot's chat and block hooks are notify-only (their WIT signatures
return nothing), and the fork splits client/server into separate WIT
worlds (`api = "0.3"`, experimental) rather than one `Hooks` trait with
two host types. Per-hook detail beyond the examples is behind the
unreachable book.

Fork: the server-mods chapter (`docs/mods.md:485-586`) plus the WIT
(`crates/horizon-mod-sdk/wit/horizon.wit`, read, not run) show this
matrix. All server hooks run where the world is simulated, never in a
client window (`docs/mods.md:556-564`).

| Hook wanted | Fork status | Evidence |
|---|---|---|
| Attack (melee, before damage) | Present, claimed items only | `item-events.hurt-entity` answers with replacement damage (`horizon.wit:1162-1167`); claims up to 256 ids, two mods may claim one item (`docs/mods.md:1153-1156`) |
| Attack on a mod's own mob | Present, player blows only | `entity-events.hurt` (`horizon.wit:1488-1518`; `docs/mods.md:1288-1301`) |
| Damage after the fact (any source) | Present, notify-only, ≤1/tick | `game-events.player-hurt` (`horizon.wit:1645`; `docs/mods.md:754-793`) |
| Kill (mob) | Present, player **melee** only | `game-events.mob-killed` (`horizon.wit:1659`; "a bow, a trident or an explosion are not told", `docs/mods.md:770`) |
| Kill (mod's own mob, any cause) | Present | `entity-events.died` (`horizon.wit:1488-1518`) |
| Death / respawn (player) | Present | `player-died`, `player-respawned` (`horizon.wit:1649-1651`) |
| Block break / place (player's own) | Present, notify-only | `block-broken`, `block-placed` (`horizon.wit:1354-1356`); opt-in via `registration.blocks` (`horizon.wit:1334`) |
| Block break by explosion/piston/mod | Missing | "Not yet. Block events are a player's own breaking and placing, not explosions, pistons or other mods" (`docs/mods.md:581`) |
| Item use (right click) | Present, main hand, claimed | `item-events.used`, `used-on-block` (`horizon.wit:1146-1155`; `docs/mods.md:1157-1164`) |
| Item use, off hand / sneaking | Vanilla keeps it | Sneaking keeps vanilla use; off hand always vanilla (`docs/mods.md:1157-1164`); left hand is "Not yet" (`docs/mods.md:1195`) |
| Entity interaction (mod's mob/block) | Present | `entity-events.used` with `takes-use` (`horizon.wit:1455-1458`); `block-use-events.used` (`horizon.wit:1218-1241`; `docs/mods.md:952-960`) |
| Entity interaction (vanilla mob) | Missing | `entity-events` covers the mod's own mobs only |
| Tick (server) | Present, opt-in | `server-events.tick`, enabled by `registration.tick` (`horizon.wit:1328,1344`) |
| Tick per stack / per mob | Present, capped batches | `inventory-tick` ≤512/call round-robin (`horizon.wit:1160`); `entity-events.tick` ≤512, first by id |
| Chat | Present, notify-only | `server-events.chat` (`horizon.wit:1346`); returns nothing |
| Container open (vanilla) | Missing | `inventory-read` (inventory, held item, open container) is a *planned* interface (`docs/mods.md:119`; `docs/api/mods.md:96`) |
| Player join / leave | Present, opt-in | `player-joined`, `player-left` via `registration.joins` (`horizon.wit:1330,1342-1343`); `players.online()` lists who is on (`horizon.wit:636-668`) |

Fallback: build combat, mastery-on-kill and crime detection around melee +
player-caused block/item events only; ranged kills, explosions, theft from
containers and vanilla-mob interaction are unobservable until an upstream
hook lands (see `mod API:` list).

### 2. Partly — Can damage be modified by weapon data (fixed stats) and by armour data?

Official docs: no damage hook is named on any reachable page; the hook
reference and Parts chapters live in the unreachable book. Whether the
official 0.2 API can modify damage could not be verified.

Fork (read, not run; per-stack byte mechanics per
`docs/spikes/02-item-data.md`):

- **Weapon data:** `hurt-entity(player, stack, entity, damage) ->
  result<f32, string>` (`horizon.wit:1162-1167`): the player struck a mob
  or player in PvP with a claimed item in the main hand; the answer
  replaces the damage (0 cancels it), "kept to nothing and four times
  vanilla's" (`docs/mods.md:1165-1170`). Only the number changes;
  knockback and sweep stay vanilla's. Limits: main hand only, melee only
  (bows/tridents are never told, `docs/mods.md:770`), no AoE blows, no
  mod cooldown (`docs/mods.md:1195-1199`).
- **Armour data:** `item-events.hurt(player, damage, source) ->
  result<f32, string>` (`horizon.wit:1169-1176`): while wearing a claimed
  item, answer how much of the blow the armour takes; what it takes is
  gone. It hears only "the hurts the game funnels by their type: falling,
  firework rockets, magic and poison effects, an ender pearl, the dragon,
  lightning, thorns" (`docs/mods.md:1175-1181`), and explicitly **not**
  "mob melee, arrows, PvP" (`docs/mods.md:1195-1199`, matching spike 2).
  So armour runes cannot react to the most common RPG damage in the fork
  snapshot.

Fallback: weapon fixed stats via claimed items + `hurt-entity`; armour via
the take hook for the listed types plus worn-armour `inventory-tick`
effects; mob-melee/arrow/PvP armour defence needs an upstream hook.

### 3. Partly — Per-player persistent data: how, how big, how safe across death and relog (mastery, reputation, quests)?

Official docs: the mod-code pieces table documents "Keep data on a player,
an entity, a block entity, a chunk or a level" via **Attachments** — so
per-player attachments are the blessed official 0.2 mechanism. The
Attachments chapter (quotas, death semantics, migration) is in the
unreachable book: could not be verified.

Fork: there is **no per-player key/value store** in the WIT (fork snapshot
only, not confirmed for 0.2). Three per-mod mechanisms combine (read, not
run):

- `saved-data` (`horizon.wit:956-972`; `docs/mods.md:1103-1134`): per-mod
  bytes on the world itself (`data/horizon/saved_data.json`), travelling
  with the world folder. Limits: keys `[a-z0-9_.-]{1,64}`, 64 KiB per
  key, **256 keys and 1 MiB per mod**. Read/written only during server
  hooks. Each mod sees only its own data.
- `storage` (`horizon.wit:99-109`; `docs/mods.md:89`): per-mod folder
  beside the mods (server's `horizon-mods/` for server mods), up to 64
  files, **4 MiB total**, 1 MiB written per call; survives reload/rebuild;
  does **not** travel with the world.
- `item-hooks` stack bytes (`horizon.wit:1089-1113`;
  `docs/mods.md:1182-1194`): up to 4 KiB per stack, saved with the stack;
  32 writes per call; count-1 stacks only. Stack bytes ride the item, so
  they go with it when it drops on death, is traded, or is lost — they are
  not death-safe storage.

Byte budget: with a naive one-key-per-player layout, 256 keys cap a world
at **256 tracked players per mod**, and 1 MiB / 256 players = **4 KiB per
player** at that cap; each of the three planned mods (mastery,
reputation, quests) gets its own 1 MiB. A mastery record (per-family
levels plus flags) is tens of bytes, a reputation table (per-settlement
standing) is hundreds of bytes, quest flags are small: all fit with
headroom. Packing several players into one 64 KiB value lifts the
256-player cap.

Safety: UUID-keyed `saved-data` lives outside the player entity, so death
and relog do not wipe it; `player-died` / `player-respawned`
(`horizon.wit:1649-1651`) let mastery/quest logic react to death
explicitly. Two limits: changes reach the file only when the world is
saved — a crash loses unsaved changes (`docs/mods.md:1128-1130`) — and
there is no versioning or migration of the bytes
(`docs/mods.md:1133-1134`).

Fallback: prefer official player attachments once the book is reachable;
until then, per-player maps keyed by UUID string (`players.online()` gives
`id`, `horizon.wit:636-668`) in `saved-data` for world-travelling state
(mastery, reputation, quests), `storage` for mod-global tuning, and stack
bytes for item-bound data only.

### 4. Partly — Boss bars, summoning entities, scaling by the number of nearby players?

Official docs: silent. No boss-bar API appears on any reachable page, and
the content-mods page documents blocks and items only (per spike 3); the
Parts-for-entities chapter is unreachable. Whether the official 0.2 API
exposes invisible mobs and ridable displays could not be verified.

Fork (read, not run; entity detail per `docs/spikes/03-entities.md`):

- **Boss bars: missing.** No `bossbar`/`boss-bar` symbol exists in the WIT
  or the mod API reference; the engine renders vanilla boss bars
  internally (`crates/horizon-client/src/game/bossbars.rs`) with no mod
  surface. Fallbacks: floating text over the boss via `displays` text
  shapes (`horizon.wit:1031-1089`, up to 1024 per mod, ride a mob),
  one-player cue sounds (`play-sound-to`), `players.tell` / `broadcast`
  messages (`horizon.wit:636-668`).
- **Summoning: present.** `entities.spawn` (`horizon.wit:1426-1486`;
  `docs/mods.md:1266-1294`): spawn a vanilla kind under the mod's tag,
  id known at once; options `no-ai`, `invisible`, `invulnerable`,
  `takes-use`, name, health. Caps: 32 spawns per call, 1024 mobs per mod,
  same dimension as simulated, no spawning inside mid-tick hooks
  (`entity_hurt`, item blows). Marks in mob save data survive restarts.
- **Scaling by nearby players: manual.** `players.online()` gives every
  player's position, dimension and health; the mod counts players near
  the arena each tick. Incoming damage scales through the `entity_hurt`
  replacement answer (0 to 4x, `docs/mods.md:1288-1301`); `set-health`
  is capped "up to its full health: 0 kills it" (`horizon.wit:1479`),
  so hit points above the body's maximum cannot be set that way —
  pick a tough body and scale the damage it takes instead. There is no
  built-in scaling factor and no custom AI goals; phases are hand-rolled
  (`entity_tick` + health checks + `effects`).
- **Outgoing boss damage cannot be scaled at all:** "Hooks for damage
  that is not a player's blow (fire, a fall, another mob's attack)" do
  not exist (`docs/mods.md:1314`).

Fallback: boss = tagged invisible tough vanilla body + ridden text/item
displays (see spike 3) + phase logic in `entity_tick`; health shown as
floating text and chat milestones, not a real boss bar, until upstream
adds one.

### 5. Partly — Behaviour in multiplayer and on a dedicated server (the launcher-exported server build), and how a mod set must match between server and client.

Official docs: the mods page states "On a server you join, a mod that runs
on both sides must match the server's: the game names the missing, extra
or different mods. A dedicated server runs native mods from a server build
the launcher exports (Multiplayer)." The hosting page describes
`horizon-server` as "one native program: no Java", started from the
launcher's Servers page (console, TPS/MSPT/RAM tiles, Players/Settings/
Backups tabs, web panel, automatic backups, crash restart) or from the
command line on a VPS (`horizon-server init/start/status/cmd/backup/
panel/update`, same program the launcher runs). The multiplayer page
states a vanilla 26.3 client can join a Horizon server and a Horizon LAN
world, and Horizon can join vanilla servers and LAN worlds, with secure
chat working.

Fork (read, not run): the run-modes table (`docs/mods.md:556-564`) has
server mods on the dedicated server, LAN host and single-player server
thread (in-frame single player runs them in the window); a client window
of any server never runs server mods. Server mods use only vanilla
messages, so vanilla clients can join, but custom registries are never
synced ("a Horizon client needs the same `.hmod` on", `docs/mods.md:1356`;
"Registry sync is a later stage"). With the same `.hmod` on a Horizon
client, content loads identically on both ends so deterministic state ids
match (`docs/mods.md:1340-1346`). "Nothing is announced or sent on join
yet" for `both`-side halves; telling whether a guest has the client half
is "Not yet" (`docs/mods.md:1247`); mod menus are missing for the
window's own player in in-frame single player (`docs/mods.md:925`).
Agreement with official: vanilla clients join; both-sides mods must match.
Difference: the fork snapshot (2026-10-29, a month older) still describes
the server as the full game client binary needing prepared resources;
the official hosting page (current) describes the launcher-exported
`horizon-server` program with Servers-page and VPS flows, which supersedes
that framing.

Fork multiplayer limits: guests' projectiles do not hit other players (no
bow PvP between guests) and a mob a guest kills counts in the host's
statistics and advancements, not the guest's (`mob_died` runs as the host;
`docs/server.md:94`) — although the kill hook itself does carry the guest
connection (`mod_mob_killed` records `Who::Local` or `Who::Conn`,
`crates/horizon-client/src/game/server_mods.rs:1969-1977`, read, not run).
Scale (`docs/server.md:99`): 20 TPS up to 50 bots, 9 to 11 TPS at 100
where vanilla's watchdog stops it. The official hosting page reports a
newer bot benchmark (less memory, ~8 s start, longer average tick than
Paper at low player counts); the two agree that small-scale hosting is
fine and large-scale tick cost is the open question.

Fallback: ship content + `both`-side code in one `.hmod` id so Horizon
clients trivially match; vanilla clients get vanilla fallbacks only (they
do not see custom registries); dedicated hosting follows the official
hosting page, not the fork's server notes.

### 6. Partly — How are performance-sensitive hooks (per tick) kept cheap?

Official docs: the make-a-mod page states WebAssembly mods run "in a
sandbox, with limits on time and memory" while native mods "are not
sandboxed" and "can do anything the player can"; both use the same API and
source, but a WebAssembly mod "can't use the native route or an API item
the API reference marks `Not on wasm`". No fuel numbers or tick budgets
appear on any reachable page.

Fork (`docs/mods.md:155-200`, read, not run): hooks are cheap by
construction — one branch per hook point with no mod on; the sandbox
(wasmtime, one Store per mod, 64 MiB cap) adds ~85 ns per empty hook call
in the documented release-build measurements. The mechanisms:

- **Opt-in registration:** `init` returns which hooks fire
  (`registration.tick/joins/chat/blocks/commands`, `horizon.wit:1328-1334`;
  client `tick`/`frame`/`chat` likewise gated, `horizon.wit:435-462`). A
  server mod that wants no tick sets `tick: false` and pays one branch
  per tick.
- **Fuel per call (WebAssembly sandbox only):** about one unit per
  instruction; budgets 2B `init`, 50M `tick`, 10M `frame`, 100M
  command/chat. A runaway loop stops only that mod. Author targets:
  **1 ms per tick, 0.1 ms per frame**, with per-mod average call time
  tracked for the Mods page (`docs/mods.md:181-189`).
- **Batched, capped host calls:** `set-blocks` ≤4096 per call
  (`horizon.wit:670-697`); spawns ≤32; effects ≤128; `tell` ≤8/call;
  `inventory-tick`/`entity_tick` ≤512 per call (round-robin / first-by-id,
  so every entry is visited); multiblock watch ~1/second; game-event
  attributes compared once per tick (hurts reported ≤1/tick as a total).
- **Read-cost rules:** `world` reads are chunk-map lookups, no world copy;
  `machine-recipes.all` / `multiblocks.all` load once before `init` —
  "call once in `init` and keep, not each tick".

Which mode the project mods use: combat-relevant mods are `side =
"server"` code mods; the project prefers WebAssembly where the API allows
(fuel-capped sandbox), native only where the API forces it (the native
route). A native build has no fuel cap but needs the launcher's trusted
build; the per-mod choice is made at M1 design time.

## Conflicts with docs/design.md and decisions for the maintainer

Who sees what, for all items below: custom registries (blocks, items) are
not synced to vanilla clients — a vanilla client that joins sees at most
vanilla fallbacks, never our models or names; client-side visuals only
reach players who installed the mod. This constrains every custom-weapon,
boss-model and effect decision.

- **§3 weapon families (sword, greatsword, axe, spear, bow, crossbow,
  staff, dagger, mace, shield, necromancer, bard): fixed damage via
  `hurt-entity` works only for melee blows with a claimed item in the
  main hand, within 0 to 4x of vanilla** (fork snapshot only, not
  confirmed for 0.2). Attack speed, reach and ranged damage (bow,
  crossbow, staff projectiles, songs) cannot be set through any fork
  hook. Decision: re-scope — melee families get full fixed stats; ranged
  families ship with vanilla handling plus code-side effects, and their
  stats wait for an upstream hook (`mod API:` 1).
- **§5 skills (AoE, cooldowns, other resources):** engine cooldowns, AoE
  damage application and status effects while worn are all "Not yet"
  (fork, `docs/mods.md:1195-1199`, snapshot only). Cooldown timers can be
  tracked code-side from tick stamps, but there is no engine cooldown
  display/lock and no hook to apply a skill's AoE damage. Decision:
  accept the gap — single-target skills with code-side cooldowns now;
  AoE and engine cooldown UI wait for upstream hooks (`mod API:` 1, 8).
- **§6 mastery from use and kills:** fork kill notices cover player melee
  kills only (`docs/mods.md:770`); ranged, explosion and other-mob kills
  are untold, so mastery cannot see them. Use-based mastery (attacks,
  block breaks) is fully hooked. Decision: accept the gap — melee/use
  mastery now; all-kill mastery waits for `mod API:` 2.
- **§10 boss damage scaling with player count:** outgoing mob damage has
  no hook (fork, `docs/mods.md:1314`, snapshot only), so a boss cannot
  hit harder with more players nearby. Incoming damage, health pool
  (within the body's maximum) and adds scale fine. Decision: accept the
  gap — scale toughness, adds and effects, not outgoing damage
  (`mod API:` 4 covers part of this).
- **§11 reputation (stealing/hurting lowers it):** stealing from
  containers is undetectable (no container-open hook, fork
  `docs/mods.md:119`); hurting locals is detectable only when struck
  with a claimed item in the main hand (`hurt-entity` reports player,
  entity and damage), not with bare hands or vanilla weapons; damage
  sources and attackers are otherwise untold (fork `docs/mods.md:794`).
  Decision: re-scope — melee/block-event/chat-only crime detection now;
  theft and full assault detection wait for `mod API:` 3 and 4.

## Test plan (for when the official SDK is reachable)

The step syntax below (`attack = {...}`, `expect.dealt`) is the fork's
TOML test harness (`docs/mods.md:249-330`, read, not run); map each item
to the official harness (`cargo horizon-mod test`, `/docs/test-a-mod`)
once the SDK is available. Each item lists numbered steps, the expected
result, and a pass/fail threshold.

1. **Weapon damage replace.** Steps: (1) claim `spike:rod`; (2) run
   `attack = { item = "spike:rod", kind = "minecraft:zombie",
   health = 20.0, damage = 4.0 }` with the hook answering 7.0; (3) read
   `expect.dealt`. Expected: 7.0. Pass: dealt equals the hook's answer.
   Fail: vanilla 4.0 lands.
2. **Weapon cancel.** Steps: (1) claim `spike:rod`; (2) run `attack`
   as above with the hook answering 0; (3) read `expect.dealt`.
   Expected: 0.0, no error. Pass: dealt is 0.0. Fail: any damage above
   0.0, or the hook errors.
3. **Armour take (listed type).** Steps: (1) wear the claimed helm;
   (2) run `hurt = { amount = 10.0, source = "minecraft:fireworks" }`
   with the hook answering 6.0; (3) read resulting health. Expected:
   net 4.0. Pass: net equals damage minus take. Fail: anything else.
4. **Armour gap (melee).** Steps: (1) wear the claimed helm; (2) have a
   zombie strike the player (melee); (3) record whether `player_hurt`
   was called. Expected (fork): the hook is not called and full vanilla
   damage lands. Pass: hook not called. Fail: hook called (the snapshot
   behaviour changed — re-examine before relying on it).
5. **Kill notice.** Steps: (1) melee-kill a zombie; (2) bow-kill a
   zombie. Expected: `mob-killed` with kind and id for (1), no notice
   for (2). Pass: melee told, ranged silent. Fail: either half differs.
6. **Block break/place.** Steps: (1) break `minecraft:oak_log`;
   (2) detonate TNT nearby. Expected: `block-broken` with the state
   string for (1), nothing for (2). Pass: player-caused told, explosion
   silent. Fail: anything else.
7. **Join/leave/chat.** Steps: (1) join as Alex; (2) send a chat line;
   (3) leave. Expected: each hook fires once, in tick order. Pass: all
   three observed exactly once. Fail: missing or duplicated.
8. **Persistence across death and relog.** Steps: (1) write UUID-keyed
   bytes to `saved-data`; (2) kill and respawn the player; (3) reload
   the world; (4) read the bytes. Expected: bit-identical. Pass:
   unchanged after death + restart. Fail: any byte differs.
9. **Boss summon + scale.** Steps: (1) spawn a tagged golem; (2) add a
   second nearby player; (3) tick. Expected: `entity_tick` sees both
   players and the damage divisor applies. Pass: dealt damage scales
   with nearby count. Fail: flat stats.
10. **Tick budget.** Steps: (1) enable `tick: true` with the §6 minimum
    work; (2) measure average call cost. Expected: under 1 ms/tick
    sustained. Pass: under budget. Fail: over budget.

## Anything missing — proposed upstream issues (`mod API:`)

1. `mod API:` damage hook for mob melee, arrows and PvP reaching worn-armour defence (fork `player_hurt` excludes them; `docs/mods.md:1195-1199`).
2. `mod API:` ranged-kill notices (bow, trident, explosion) in kill hooks (fork melee-only; `docs/mods.md:770,794`).
3. `mod API:` container-open / inventory-take notices for crime detection (planned `inventory-read`, unbuilt; `docs/mods.md:119`).
4. `mod API:` vanilla-mob interaction + damage-source/attacker in hurt notices (`docs/mods.md:794-795`).
5. `mod API:` boss-bar (or top-screen progress) API for server mods (no surface in fork WIT).
6. `mod API:` cancelable chat / block-break verdicts if moderation or protection mods are in scope (fork hooks return nothing).
7. `mod API:` per-player namespaced persistent store, or confirmation of UUID-keyed `saved-data` / attachments as the blessed pattern.
8. `mod API:` off-hand item use + breaking blocks with a mod tool (durability/efficiency hooks) (`docs/mods.md:1195`).

## Read-only references

Fork examples cited by path (read, not run): `crates/horizon-mod-sdk/examples/welcome`
(joins/tick/chat/commands), `beacons` (`world` reads + typed commands),
`cells` (block entities, `item-hooks` staff/shield, `saved-data` grids,
sentinel boss recipe, `entity_tick`/`entity_hurt`/`entity_used`), and the
`spin-lib`/`spin-bell` pair (`inter-mod` request/answer in one tick).
Official pages read for this revision: `/docs/mod-code`, `/docs/mods`,
`/docs/hosting`, `/docs/multiplayer`, `/docs/make-a-mod`.

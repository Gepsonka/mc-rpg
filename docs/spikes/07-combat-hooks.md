# Spike 07: Combat, game hooks and multiplayer

Date: 2026-11-29. Ticket: issue #7 (`rpg_weapons` damage, `rpg_armor` defence,
`rpg_mastery` / `rpg_reputation` / `rpg_quests` per-player data, `rpg_bosses`
bars and scaling, multiplayer).

## Sources and how they were checked

- **Official docs (playhorizon.dev, API 0.2):** the `horizon-rust/horizon`
  GitHub repo (modding book + `horizon-mod-api` rustdoc) still returns
  **HTTP 404** (re-checked 2026-11-29 with `curl -sI`, same result as spike
  01 on 2026-11-28). The docs site itself is a JavaScript app: `curl`
  returns only the app shell, so no official page text could be compared
  directly this run. Where "Official docs" below cites content, it is the
  2026-11-28 research already recorded in `docs/feasibility.md` (API
  `0.2`, `mod_api::Hooks`, manifest `side`, content-mods-refuse-unknown-keys,
  mismatched clients refused on join), plus the `mod-code` page's own
  summary ("one Rust crate whose root implements `mod_api::Hooks`").
- **Fork (Qwerner88880/horizon-game, snapshot b98aa12, 2026-10-29,
  WIT package `horizon:mods@0.1.0`, server mods `api = "0.3"`):** read-only
  (`grep -n`, `sed -n` ranges). Nothing from it was built, run, installed
  or executed: all fork findings below are **read, not run**. The fork API
  and the official 0.2 API may differ a lot; every fork-only finding is
  marked as such and is at best Likely against the official API.
- Related spikes: only `docs/spikes/01-tooling.md` exists in this worktree;
  spikes #2–#6 were not present, so fork item/entity/effects findings used
  here are cited directly instead of by reference.

## Verdicts

| # | Question | Verdict |
|---|---|---|
| 1 | Which hooks exist (attack, damage, kill, block break, item use, interaction, tick, chat, container open, player join)? | **Partly** |
| 2 | Can damage be modified by weapon data and by armour data? | **Partly** |
| 3 | Per-player persistent data (how, how big, how safe)? | **Partly** |
| 4 | Boss bars, summoning, scaling by nearby players? | **Partly** |
| 5 | Multiplayer, dedicated server, client/server mod-set match? | **Partly** |
| 6 | How are per-tick hooks kept cheap? | **Partly** |

"Partly" everywhere means the same thing: the fork snapshot shows a
concrete mechanism (path:line below), but none of it is confirmed against
the official 0.2 API, and each question has at least one gap that needs a
fallback or an upstream issue.

### 1. Partly — hook coverage (attack yes, container-open and cancels no)

Official docs: silent at the level of individual hooks (book unreachable);
the feasibility research records only that code mods exist (`mod_api::Hooks`)
and that content mods refuse unknown keys.

Fork: the server-mods chapter (`docs/mods.md`) plus the WIT
(`crates/horizon-mod-sdk/wit/horizon.wit`, read, not run) show this matrix.
All server hooks run where the world is simulated (dedicated server, LAN
host, single-player server thread), never in a client window
(`docs/mods.md:556-568`).

| Hook wanted | Fork status | Evidence |
|---|---|---|
| Attack (melee, before damage) | Present, claimed items only | `item-events.hurt-entity` answers with replacement damage, `horizon.wit:1167` |
| Attack on a mod's own mob | Present, player blows only | `entity-events.hurt`, `horizon.wit:1488-1518` |
| Damage after the fact (any source) | Present, notify-only, ≤1/tick | `game-events.player-hurt`, `horizon.wit:1645` |
| Kill (mob) | Present, player **melee** only | `game-events.mob-killed`, `horizon.wit:1659`; "a bow, a trident or an explosion are not told" (`docs/mods.md:765`) |
| Kill (mod's own mob, any cause) | Present | `entity-events.died`, `horizon.wit:1488-1518` |
| Death / respawn (player) | Present | `player-died`, `player-respawned`, `horizon.wit:1649-1651` |
| Block break / place (player's own) | Present, notify-only | `block-broken`, `block-placed`, `horizon.wit:1354-1356`; opt-in via `registration.blocks` (`horizon.wit:1334`) |
| Block break by explosion/piston/mod | Missing | "Not yet. Block events are a player's own breaking and placing, not explosions, pistons or other mods" (`docs/mods.md:581`) |
| Item use (right click) | Present, main hand, claimed items | `item-events.used`, `used-on-block`, `horizon.wit:1146-1155` |
| Item use, off hand / sneaking | Vanilla keeps it | Sneaking player keeps vanilla use; off hand always vanilla (`docs/mods.md:1147-1152`); left hand "Not yet" (`docs/mods.md:1195`) |
| Entity interaction (mod's mob/block) | Present | `entity-events.used` with `takes-use` (`horizon.wit:1455-1458`); `block-use-events.used` (`horizon.wit:1218-1241`) |
| Entity interaction (vanilla mob) | Missing | No hook names vanilla-mob interaction; `entity-events` covers the mod's own mobs only |
| Tick (server) | Present, opt-in | `server-events.tick`, enabled by `registration.tick` (`horizon.wit:1328,1344`) |
| Tick per stack / per mob | Present, capped batches | `inventory-tick` ≤512/call round-robin (`horizon.wit:1160`); `entity-events.tick` ≤512, first by id |
| Chat | Present, notify-only | `server-events.chat`, `horizon.wit:1346`; returns nothing, so nothing to cancel with |
| Container open (vanilla) | Missing | `inventory-read` (inventory, held item, open container) is a *planned* interface, "not built" (`docs/mods.md:119`, `docs/api/mods.md:96`) |
| Player join / leave | Present, opt-in | `player-joined`, `player-left` via `registration.joins` (`horizon.wit:1330,1342-1343`); `players.online()` lists who is on (`horizon.wit:636-668`) |

Fallback: design combat, mastery-on-kill and crime detection around
melee + player-caused block/item events only; treat ranged kills,
explosions, theft-from-containers and vanilla-mob interaction as
unobservable until an upstream hook lands (see `mod API:` list).

### 2. Partly — weapons yes (0–4x), armour yes but narrow

Official docs: silent on damage hooks (book unreachable).

Fork: two separate replace-style hooks, both read, not run.

- **Weapon data:** `hurt-entity(player, stack, entity, damage) ->
  result<f32, string>` (`horizon.wit:1162-1167`): the player struck a mob
  or player in PvP with a claimed item in the main hand; the answer
  replaces the damage (0 cancels it), clamped to "nothing and four times
  vanilla's" (`docs/mods.md:1153-1157`). The claim covers a vanilla item or
  a content mod's item by id (up to 256, `docs/mods.md:1143-1145`), and the
  stack carries the mod's own bytes (fixed stats, charge), so fixed weapon
  stats are computable per blow. Only the number changes; knockback and
  sweep stay vanilla. Limits: main hand only, melee only (bows/tridents are
  never told, `docs/mods.md:765`), no AoE blows, no mod cooldown
  (`docs/mods.md:1195-1199`).
- **Armour data:** `item-events.hurt(player, damage, source) -> result<f32,
  string>` (`horizon.wit:1169-1176`): while wearing a claimed item, answer
  how much of the blow the armour takes; what it takes is gone. But it
  hears only "the hurts the game funnels by their type: falling, firework
  rockets, magic and poison effects, an ender pearl, the dragon, lightning,
  thorns" (`docs/mods.md:1166-1169`), and explicitly **not** "mob melee,
  arrows, PvP" (`docs/mods.md:1195-1199`). So armour runes cannot react to
  the most common RPG damage (a zombie's hit, a skeleton's arrow, another
  player) in the fork snapshot.

Fallback: weapon fixed stats via claimed items + `hurt-entity`; armour via
the take hook for the listed types only, plus `inventory-tick` worn-armour
effects (status-effect-style bonuses are "Not yet", `docs/mods.md:1195`).
Mob-melee/arrow/PvP armour defence needs an upstream hook.

### 3. Partly — no per-player store; per-mod stores + stack bytes suffice

Official docs: the feasibility research records "attachments on the player"
as Likely (docs list attachments for a player, entity, block entity, chunk,
level). No quotas confirmed officially.

Fork: there is **no per-player key/value store** in the WIT. Three
mechanisms combine to cover mastery, reputation and quests (all read, not
run):

- `saved-data` (`horizon.wit:956-972`, `docs/mods.md:1103-1136`): per-mod
  bytes on the world itself (`data/horizon/saved_data.json`), travelling
  with the world folder. Limits: keys `[a-z0-9_.-]{1,64}`, 64 KiB per key,
  256 keys, 1 MiB per mod; read/written only during server hooks; each mod
  sees only its own data; a disabled mod's data waits for it.
- `storage` (`horizon.wit:99-109`, `docs/mods.md:89`): per-mod folder
  beside the mods (server's `horizon-mods/` for server mods), up to 64
  files, 4 MiB total, 1 MiB written per call; survives reload/rebuild; does
  **not** travel with the world.
- `item-hooks` stack bytes (`horizon.wit:1089-1113`, `docs/mods.md:1170-1183`):
  up to 4 KiB per stack, saved with the stack through slots, players and
  world saves; a stack carrying data keeps count 1 (splits copy components);
  max 32 writes per call; server-hooks-only.

Safety: all three live outside the player entity, so **death and relog do
not wipe them**; `player-died` / `player-respawned` (`horizon.wit:1649-1651`)
let mastery/quest logic react to death explicitly. Sizes are ample for
mastery curves, reputation tables and quest flags (small structured bytes).
The missing piece is namespacing: the mod keys by player UUID string
itself (`players.online()` gives `id`, `horizon.wit:636-668`).

Fallback: per-player maps keyed by UUID in `saved-data` (world-travelling:
mastery, reputation, quests) and `storage` (mod-global tuning); stack bytes
for item-bound data. If the official 0.2 API has real player attachments,
prefer them and keep the UUID-keyed layout as the standalone fallback.

### 4. Partly — no boss bar; summoning and manual scaling present

Official docs: silent (boss bar API recorded "unverified" in feasibility).

Fork (read, not run):

- **Boss bars: missing.** No `bossbar`/`boss-bar` symbol exists in the WIT
  or the mod API reference; the engine renders vanilla boss bars
  internally (`crates/horizon-client/src/game/bossbars.rs`) with no mod
  surface. Nearest fallbacks: floating text over the boss via
  `displays` text shapes (`horizon.wit:1031-1089`, up to 1024 per mod, ride
  a mob), one-player cue sounds (`play-sound-to`), and `players.tell` /
  `broadcast` messages (`horizon.wit:636-668`).
- **Summoning: present.** `entities.spawn` (`horizon.wit:1426-1486`,
  `docs/mods.md:1266-1294`): spawn a vanilla kind under the mod's tag near
  a position, id known at once; options for `no-ai`, `invisible`,
  `invulnerable`, `takes-use`, name and health. Caps: 32 spawns per call,
  1024 mobs per mod, same dimension as simulated, and no spawning inside
  mid-tick hooks (`entity_hurt`, item blows). Marks in mob save data
  (`Tags: horizon_mod:<id>`) survive restarts.
- **Scaling by nearby players: manual, present primitives.**
  `players.online()` gives every player's position, dimension and health;
  the mod counts players near the arena each tick and buffs via
  `set-health`, damage replacement in `entity_hurt`, and spawned adds.
  Display models over a hidden vanilla body (`invisible` + `displays.ride`,
  `docs/mods.md:1256-1264`) are the fork's stated boss recipe. No built-in
  scaling factor; phases are hand-rolled (`entity_tick` + health checks +
  `effects`).
- Limits: steering is `teleport`/`push` per tick (no custom AI goals);
  non-player damage (fire, falls, other mobs) never reaches hooks
  (`docs/mods.md:1314`); effects cap 128/call; only the simulated
  dimension is heard.

Fallback: boss = tagged invisible vanilla tough body + ridden text/item
displays + phase logic in `entity_tick`; health shown as floating text and
chat milestones, not a real boss bar, until upstream adds one.

Design note: `docs/design.md` §10 (bosses scale with nearby players,
summoning rituals, phases, drop chains) is implementable on the fork API
except the health-bar presentation; §11 (reputation falls when "hurting
locals", rises on quests) is only partly observable — see Q1 gaps. The
maintainer must decide whether reputation crime detection waits for
upstream hooks or ships melee/block-event-only (stealing from containers
would be undetectable).

### 5. Partly — dedicated server + vanilla clients yes; exact match rules partly official

Official docs: a client whose content mods differ from the server's is
refused on join (recorded Confirmed in feasibility from the docs site).

Fork (`docs/mods.md:556-568`, `docs/mods.md:Multiplayer`, `docs/server.md`,
all read, not run):

- **Where server mods run:** dedicated server (`--dedicated`,
  `horizon-server`), LAN host, or single player's server thread; in-frame
  single player runs them in the window beside client mods. A client window
  of any server never runs server mods.
- **Vanilla clients:** server mods use only vanilla messages, so "any
  client, vanilla or Horizon, can join" (`docs/mods.md:Multiplayer`). What
  vanilla clients do **not** get: custom registries are never synced ("a
  vanilla client joins but does not see a server mod's blocks",
  `docs/mods.md:1356`; "Registry sync is a later stage"). Client mods run
  only for players who install them; the server cannot see them.
- **Mod-set match:** a Horizon client needs the same `.hmod` on — content
  loads from the same file on both ends so deterministic state ids match
  (`docs/mods.md:1320-1354`). "Nothing is announced or sent on join yet"
  for `both`-side halves (`docs/mods.md:Multiplayer`); telling whether a
  guest has the client half is "Not yet" (`docs/mods.md:1247`). Officially
  (0.2): content-mod mismatch is refused on join; both-sides code-mod
  match text is in feasibility only.
- **Launcher-exported / dedicated build:** the fork's server is the full
  game client binary (46.8 MB + 589 MB prepared resources;
  `docs/server.md:43-66`); resources come from `horizon-prepare`, which
  needs a JDK and an official-launcher client install — "awkward on a
  headless VPS" (`docs/server.md:86-100`). The 0.2 launcher-exported server
  build was not observable from here.

Fallback: ship content + `both`-side code in one `.hmod` id so Horizon
clients trivially match; assume vanilla clients see vanilla fallbacks only
(no custom blocks/items); dedicated hosting follows the 0.2 launcher docs,
not this spike.

### 6. Partly — opt-in ticks, fuel, caps, measured nanosecond-scale hooks

Official docs: silent on budgets (book unreachable); the 0.2 WebAssembly
sandbox has time/memory limits per the feasibility research, numbers
unconfirmed.

Fork (`docs/mods.md:26-200`, read, not run): hooks are cheap by
construction — with no mod on, each hook point costs one branch; the
sandbox (wasmtime, one Store per mod, 64 MiB cap) adds ~85 ns per empty
hook call (measured release-build figures in `docs/mods.md:Performance`,
read, not run). The mechanisms:

- **Opt-in registration:** `init` returns which hooks fire
  (`registration.tick/joins/chat/blocks/commands`); a server mod that
  wants no tick sets `tick: false` and pays one branch per tick.
  Client `tick`/`frame`/`chat` are likewise gated (`horizon.wit:435-462`).
- **Fuel per call:** ~1 unit per instruction; budgets 2B `init`, 50M
  `tick`, 10M `frame`, 100M command/chat; overruns stop only that mod
  (chat notice, Mods-page mark). Targets for authors: **1 ms per tick,
  0.1 ms per frame**, with per-mod average call cost tracked for the Mods
  page.
- **Batched, capped host calls:** `set-blocks` ≤4096, spawns ≤32, effects
  ≤128, `tell` ≤8/call, `inventory-tick`/`entity_tick` ≤512 per call
  (round-robin / first-by-id so every entry is visited), multiblock watch
  ~1/second, game-event attributes compared once per tick (hurts reported
  ≤1/tick as a total).
- **Read-cost rules:** `world` reads are chunk-map lookups, no world copy;
  `machine-recipes.all` / `multiblocks.all` are loaded once before `init`
  — "call once in `init` and keep, not each tick".

Fallback (applies to any API version): subscribe only to needed hooks;
cache static data at init; keep per-tick work to nearby players/mobs;
batch host calls at the documented caps; never block for an answer
(`inter-mod` delivers within the tick in rounds instead).

## Test plan (for when the official SDK is reachable)

Each item: steps, expected result, pass/fail threshold. Run with
`cargo horizon-mod test`-style scripts (fork reference
`docs/mods.md:249-330`, read, not run) or the equivalent official harness.

1. **Weapon damage replace:** claim `spike:rod`; `attack = { item,
   kind = "minecraft:zombie", health = 20.0, damage = 4.0 }`;
   `expect.dealt = 7.0`. Pass: dealt equals the hook's answer; fail:
   vanilla 4.0 lands.
2. **Weapon cancel:** answer 0; `expect.dealt = 0.0`. Pass: no damage, no
   error cancels nothing else.
3. **Armour take (listed type):** `hurt = { amount = 10.0, source =
   "minecraft:fireworks" }`, answer 6.0; expect 4.0 net. Pass: net equals
   damage minus take.
4. **Armour gap (melee):** player struck by a zombie while wearing the
   claimed armour; expect hook NOT called (fork) — documents the upstream
   gap. Pass: behaviour matches the documented limitation either way.
5. **Kill notice:** melee kill of a zombie; expect `mob-killed` with kind
   and id. Ranged (bow) kill; expect NO notice (fork). Pass: melee told,
   ranged silent.
6. **Block break/place:** break `minecraft:oak_log`; expect `block-broken`
   with state string; explosion break; expect nothing. Pass: player-caused
   told, explosion silent.
7. **Join/leave/chat:** join as Alex, send chat, leave; expect hooks in
   tick order. Pass: all three observed exactly once.
8. **Persistence across relog and death:** write UUID-keyed bytes to
   `saved-data`, kill and respawn the player, reload the world; expect
   bytes unchanged. Pass: bit-identical after death + restart.
9. **Boss summon + scale:** spawn tagged golem, add a second nearby
   player, tick; expect `entity_tick` sees both, health buff applied.
   Pass: damage/HP scale with nearby count; fail: flat stats.
10. **Tick budget:** mod with `tick: true` doing the §6 minimum; measure
    average call cost. Pass: under 1 ms/tick sustained.

## Anything missing — proposed upstream issues (`mod API:`)

1. `mod API:` damage hook for mob melee, arrows and PvP reaching worn-armour defence (fork `player_hurt` excludes them; `docs/mods.md:1195-1199`).
2. `mod API:` ranged-kill notices (bow, trident, explosion) in kill hooks (fork melee-only; `docs/mods.md:765,794`).
3. `mod API:` container-open / inventory-take notices for crime detection (planned `inventory-read`, unbuilt; `docs/mods.md:119`).
4. `mod API:` vanilla-mob interaction + damage-source/attacker in hurt notices (`docs/mods.md:794-795`).
5. `mod API:` boss-bar (or top-screen progress) API for server mods (no surface in fork WIT).
6. `mod API:` cancelable chat / block-break verdicts if moderation/protection mods are in scope (fork hooks return nothing).
7. `mod API:` per-player namespaced persistent store (or confirm UUID-keyed `saved-data` as the blessed pattern).
8. `mod API:` off-hand item use + block breaking with a mod tool (durability/efficiency hooks) (`docs/mods.md:1195`).

## No feature code

Nothing was added under `mods/`. No example was built or run; fork
examples cited as read-only references: `crates/horizon-mod-sdk/examples/welcome`
(joins/tick/chat/commands), `beacons` (`world` reads + typed commands),
`cells` (block entities, `item-hooks` staff/shield, `saved-data` grids,
sentinel boss recipe, `entity_tick`/`entity_hurt`/`entity_used`), and the
`spin-lib`/`spin-bell` pair (`inter-mod` request/answer in one tick).

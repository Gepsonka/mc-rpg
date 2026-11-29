# Game design

The design decisions for Horizon RPG, taken from the maintainer's answers (2026-11-28). Each section is one of the original feature points. **Decided** means the maintainer said it. **My reading** marks a place where an answer was short and I interpreted it: please correct me. **Open** means still to decide, usually on purpose.

The guiding rule for structure is in the README: every big subsystem is its own standalone mod.

---

## 0. Core principles

- **A full, lived-in world.** Cool NPCs, big towns, castles, local side quests like in *The Witcher* (kill something, kill a number of things, bring a number of items for gold), under a larger *corruption* storyline.
- **No character levelling (for now).** There is no XP and no player level. Strength comes from **weapon and tool mastery** and from **runes on weapons and armour**. This is a deliberate difference from most RPGs.
- **No classes.** Weapon mastery only. Hybrid builds are allowed but not specially rewarded.
- **Blocky.** Every model, icon and effect stays true to Minecraft's art style.
- **Configurable.** Visual effects in particular can be turned down or off.

---

## 1. Storyline

**Decided**
- The player is **a nobody**. No chosen one, no royal blood.
- The world is under a **corruption** scheme: a spreading force that has corrupted regions, creatures, and some castles.
- It is told **all the ways**: NPC dialogue, books and lore items, set-piece or cutscene-style moments, and the world itself (ruins, environmental storytelling).

**Open**
- Where the corruption comes from, and the final antagonist.
- The corruption system itself needs more design (see section 11 and [decisions.md](decisions.md)).
- How the five opening bosses connect to the story (see section 10).

---

## 2. Quests

**Decided**
- **Several parallel questlines, each tied to a region.** No single linear chain.
- **Local side quests** in the Witcher style: hunting, collecting, delivery, escort and so on, with **gold** as a common reward.
- Quests come from **all sources**: NPCs, notice boards in settlements, and found items (notes, maps, relics).
- A **quest journal UI**.
- **Rewards:** weapons, runes, gold and **reputation**. **Not XP.**

**My reading**
- Reputation is **local to a settlement or region**, see section 11.
- Gold is an item-based currency (no new API needed), earned from quests and trade.

**Open**
- Journal layout (tabs by region, active versus finished, map pins).
- Whether quests can fail or time out.

---

## 3. Weapons

**Decided**
- Weapon families: sword, greatsword, axe, spear, bow, crossbow, staff, dagger, mace, shield, **plus a necromancer weapon and a bard weapon**.
- **Six rarity tiers, from common (green) to mythic (gold).**
- Obtained **three ways**: found in the world (chests, dungeons), crafted, and dropped by bosses.
- **Fixed stats.** No random rolls. A given weapon is always the same weapon.

**My reading**
- Tiers: common, uncommon, rare, epic, legendary, mythic. The engine only has four rarities (common to epic) and colours the item name from them. We colour our own six in code, starting at green for common and ending at gold for mythic, and ignore the engine's names.
- Necromancer weapon: a staff or tome whose skills raise and command minions. Bard weapon: an instrument whose skills are songs that buff allies and debuff enemies in an area.

**Open**
- Exact stat model (damage, speed, reach, per-family quirks) and the exact colour of the middle tiers.
- Whether crafting can produce every tier or only the lower ones.

---

## 4. Runes

**Decided**
- For now **runes replace vanilla enchantments.**
- **Slot count increases with rarity.**
- Runes can be **found anywhere**: chests, dungeons, mob drops. The **rarity and level of a rune depend on the strength of its source** (the region, the dungeon, the mob).
- A **rune table** engraves runes.
- Engravings **can be removed**.
- Runes also go on **armour** (that is where defence and many stats come from, since there is no levelling).
- **Elemental runes**, each element giving its own damage, effects and skills:

| Element | What it does |
|---|---|
| Earth | Raises health |
| Water | Frost damage, water-type damage and skills |
| Fire | Fire damage |
| Blood | Blood steal |
| Sun | **Open** (the maintainer does not know yet) |
| Void | **Open** |
| …and more | The list is meant to grow |

**My reading**
- "Strength of the mod" in the answer means the strength of the **mob** (or source) that dropped it.

**Open**
- What sun and void do. Suggestions: sun = radiant damage, extra against undead and corrupted, light healing for allies; void = ignores armour or drains resources.
- More elements. Suggestions: wind or storm, nature or life, death (natural for the necromancer), sound (natural for the bard).
- Whether a removed rune is kept, damaged, or destroyed.
- Whether runes can be combined or upgraded.

---

## 5. Skills

**Decided**
- Skills are triggered with **hotkeys**. Skill **icons** match the Minecraft art style.
- **Some skills use a cooldown, some cost another resource.**
- Skills are unlocked by **mastery**, and there are **books that raise mastery** (see section 6).
- Elements matter: elemental runes change a skill's damage type and effects.

**Open**
- Number of skills per weapon family (decided later).
- The other resources (stamina, a mana-like pool, blood, and so on) and how they refill.
- How many skill hotkeys, and the slot UI (hotbar-like bar or radial).

---

## 6. Mastery (no classes)

**Decided**
- Mastery grows from **both use and kills**.
- It applies to **weapons and tools** (the maintainer's wording: "weapon or tool mastery").
- Hybrids (for example sword plus staff) are **not specially rewarded**.
- **Level caps and the late-game design are decided later**, at the late-game design phase.

**My reading**
- Mastery is per weapon family (and per tool type), not per item.

**Open**
- What tool mastery gives (mining speed, extra drops, durability, special tool skills).
- Caps, per family and overall.
- How mastery books work (single use, tiers, found or bought).

---

## 7. Rune visual effects (3D)

**Decided**
- A **wide range of effects eventually**, but **start with the first set**: glowing blades, orbiting cubes, trails, particles and auras.
- Effects are **always visible, but configurable**.
- **Generated first**: effects are built from combinable pieces (colour, shape, motion), not hand-made per combination. Hand-designed signature effects may come later.

**Open**
- Whether the order of runes matters (A+B different from B+A).
- How the generator maps rune sets to effects, with a performance budget for crowded fights.

---

## 8. Dungeons

**Decided**
- Dungeons **underground, in the sky and in hell** (the Nether), **handcrafted and procedurally generated**, plus **boss lairs**.
- **Keys** gate mission-critical and story-critical dungeons. The others are open to enter.
- Both handcrafted and procedural types ship.

**Open**
- Puzzles and traps, and how dungeon layouts relate to region strength.

---

## 9. Mobs

**Decided**
- Anything that suits the zone, **faithful to the region's theme**.
- **Brand new models and AI** (not re-skins).
- Mobs **scale with distance from spawn**. Each region has a strength tier that rises with distance.

**Open**
- Mob roster per region.
- This is the biggest API risk in the project: see the README feasibility table.

**Decided after M0 (2026-11-29, [decisions.md](decisions.md))**
- The maintainer does **not** accept re-skinned vanilla mobs as a stand-in. `rpg_mobs` (and `rpg_bosses`, which need real entities) wait for a complete mob mod system upstream: new entity types with their own models and AI. Until then they are blocked, not started.

---

## 10. Bosses

**Decided**
- **About five** to start. The final number is open.
- They have **phases**. **Some have arenas, some are summoned by the player.**
- Each boss **drops something essential to defeat the next boss**, so the bosses form a chain.
- They **scale with the number of nearby players**.

**Open**
- Which boss is where, and what each drops.
- The summoning ritual or item for the summoned ones.

---

## 11. Settlements, castles and reputation

**Decided**
- **Medieval-scale** places: hamlets, villages, towns, **big city fortresses** and castles.
- **Friendly places are safe**, with traders, quest givers and craftspeople.
- **Castles come in two kinds, normal friendly ones and corrupted ones.**
- A **reputation system**: it runs from **overly friendly to hostile**, and has a **range** (a settlement and its area). Stealing from or hurting locals lowers it. Completing local quests raises it.
- Settlements **spawn naturally**, **connected by roads with road signs**, at **reasonable distances** from each other.

**Open**
- Consequences at each reputation step (prices, guards, refusal of service, being attacked).
- Whether crimes spread to neighbouring settlements.
- How roads are generated between settlements (see README feasibility).

**Decided after M0 (2026-11-29, [decisions.md](decisions.md))**
- Roads are **runtime-built**: paved lazily near players, in loaded chunks only (remote roads do not exist until someone goes there).
- Corruption (sections 1 and 11) **needs more design** before any implementation: what spreads, how it advances, what it does to blocks, mobs and settlements, and how a player stops it. The simple block-level proposal from spike 6 is not accepted yet. Tracked in the issue "Design: the corruption system".

---

## 12. Summary of open design questions

1. Sun and void rune effects; more elements.
2. Skills per weapon, resources, hotkey UI.
3. Mastery caps and what tool mastery gives (late-game phase).
4. Whether rune order matters for effects.
5. Boss roster and the drop chain.
6. Reputation consequences and crime spread.
7. Journal layout and whether quests can fail.
8. Corruption origin and the final antagonist.

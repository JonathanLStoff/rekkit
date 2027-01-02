---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:o3-bonus
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aspects', '@thaumcraft-3-research-18', '@thaumcraft-3-research-19', '@thaumcraft-3-research-20']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Aspects of potions, enchantments and gear

Pure logic, tables by id: what potion effects, a filled jar, armour, swords, bows, tools and enchantments add, then the cap of five. Which two classes `vi` and `uo` are is unconfirmed: settle it from their damage values. Newer enchantments and effects add only Magic. Done: a test for every line of both tables passes. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. Left for this ticket by others (detail in issues/<name>/item.md): make sure a ticket covers the potion and filled jar aspects added at look-up (thaumcraft-3-make). Also left for it by others (detail in issues/<name>/item.md): potion, filled jar and enchantment aspects in aspects/bonus.rs (thaumcraft-3-potion).

Size: ~100k tokens.
Covers: derived_aspects
Read first: spec Aspects worked out from recipes, Bonus aspects of gear
Java: ThaumcraftCraftingManager:407-474, ThaumcraftCraftingManager:479-598
Files: mods/thaumrust_3/src/aspects/bonus.rs

## Comments

### 2026-12-28T15:37:36Z · @domain-builder

[domain-builder] done: aspects/bonus.rs: aspects of potions, filled jars, gear and enchantments, merged and capped at five, with a test for every line of both tables. Pure logic; nothing calls it yet.
Files: mods/thaumrust_3/src/aspects/bonus.rs
STATUS: done
FILES: mods/thaumrust_3/src/aspects/bonus.rs
TEST: cargo test -q (808 passed), cargo clippy --all-targets -D warnings (clean), make contract-check OWNER=domain-builder (matches): all pass. No scenario was played.
API: with_contents(list, item) adds jar essentia and potion effects, for every look-up; with_bonus(list, item, gear) adds gear and enchantments, for the stack itself only; gear(id) knows vanilla's and this mod's gear, None for other mods' (the caller can build a Gear from the game's numbers).
vi/uo: uo is the hoe, shown by ItemElementalHoe extends uo. vi is taken as shears: no Thaumcraft class extends it, so this rests on the vanilla obfuscated names being in alphabetical order (su armour, tb bow, tw tool, uo hoe, up Item, va potion, vi, vu sword), not on direct proof. By durability: shears 238 gives Tool 4; hoes give wood 1, gold 1, stone 2, iron 4, diamond 8.
Choices for things newer than 1.4.7: copper and netherite gear use the same formulas with their own numbers; lingering potions count as thrown; strong slowness and turtle master use today's effect levels; crossbow, trident and mace get no gear bonus. The potion, gear and durability numbers of vanilla are written in the file from knowledge of the game, not read from its data.
DEFERRED: callers (see follow_ups); the hover display's text and place are not in this file.
CORE-NEEDS: none

## Resolution

### 2026-12-28T15:37:36Z · @conductor

aspects/bonus.rs: aspects of potions, filled jars, gear and enchantments, merged and capped at five, with a test for every line of both tables. Pure logic; nothing calls it yet.

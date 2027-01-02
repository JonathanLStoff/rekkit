---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-wand-basic
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-attack', '@thaumcraft-3-attack-2', '@thaumcraft-3-attack-3', '@thaumcraft-3-aura-8', '@thaumcraft-3-enchantments-3', '@thaumcraft-3-item-92', '@thaumcraft-3-world', '@thaumcraft-3-world-2', '@thaumcraft-3-world-3']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Charged wands: wear, Frugal, Charging

What all charged wands share: wear with Frugal, regaining it with Charging in any slot (5, Equal Trade 4, for 1 vis every 50 ticks), reading Potency and Wand Fortune, and a pull counter per player for the 50-tick streams. Vis comes from the aura system: call its functions, do not copy it. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~80k tokens.
Covers: wand_of_fire, wand_of_frost, wand_of_equal_trade
Read first: spec Charged wands
Java: ItemWandBasic:47-69, ItemWandFire:21-45
Files: mods/thaumrust_3/src/items/charged_wand.rs, mods/thaumrust_3/hooks/src/glue/items/attack_wands.rs

## Comments

### 2026-12-28T16:31:41Z · @domain-builder

[domain-builder] done: The shared part of the five charged wands: wear with Frugal, Charging in any slot, enchantment levels, and a pull count per player. Compiled and unit-tested, not played.
Files: mods/thaumrust_3/src/items/charged_wand.rs, mods/thaumrust_3/src/items/mod.rs, mods/thaumrust_3/hooks/src/glue/items/attack_wands.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/items.md
TEST: cargo test (domain) pass, 942 + 1, 5 of them new; cargo clippy (domain, -D warnings) clean; hooks crate tests pass, 335; make contract-check OWNER=domain-builder clean. No scenario was played.
Done in the game code: Charging for all five wands (inventory_tick, main slots and off hand, as the casting wands) and no re-equip bob; pulls are forgotten at logout and server stop (two lines in lib.rs).
For the callers: attack_wands::{wear, wear_slot, enchants, pulls} and ChargedWand::{pull_wear, pull_ends, uses_left}; described in items.md.
Kept from the Java: a creative player's wand with Charging takes the vis but does not mend (ItemStack.damageItem does nothing in creative).
Differs from the Java: the wand breaks when its damage reaches the durability, by the engine's rule, as the contract scenarios expect.
DEFERRED: what each wand does (streams, shard, swaps, melee) belongs to thaumcraft-3-wands, thaumcraft-3-wand and thaumcraft-3-wand-3, so the Frugal and use scenarios cannot pass before them. The equal trade notes (sound, one swap a tick, dropped swaps, remembered state) are for thaumcraft-3-wand-3's swap_queue.rs.
CORE-NEEDS: none.

## Resolution

### 2026-12-28T16:31:41Z · @conductor

The shared part of the five charged wands: wear with Frugal, Charging in any slot, enchantment levels, and a pull count per player. Compiled and unit-tested, not played.

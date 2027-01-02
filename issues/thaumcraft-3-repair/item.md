---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-gear-repair
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-8', '@thaumcraft-3-enchantments-3', '@thaumcraft-3-item-91', '@thaumcraft-3-mobs', '@thaumcraft-3-mobs-2', '@thaumcraft-3-robes', '@thaumcraft-3-robes-2', '@thaumcraft-3-robes-3', '@thaumcraft-3-thaumium', '@thaumcraft-3-thaumium-2', '@thaumcraft-3-thaumium-3', '@thaumcraft-3-thaumium-4', '@thaumcraft-3-thaumium-5', '@thaumcraft-3-thaumium-6', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Repair: gear mends with vis

Every tick over inventory and armour: gear with the Repair enchantment mends 1 for 1 vis every 40 or 20 ticks. Works on the item tag of everything repairable by vis, elemental tools too. The enchantment itself is another part's. Vis comes from the aura system: call its functions, do not copy it. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~100k tokens.
Covers: thaumium_shovel, thaumium_pickaxe, thaumium_axe, thaumium_sword, thaumium_hoe, thaumium_helmet, thaumium_chestplate, thaumium_leggings, thaumium_boots, thaumaturges_robe, thaumaturges_leggings, thaumaturges_boots, gear
Read first: spec Repair by vis
Java: EventHandler:194-241, ItemThaumiumPickaxe:26-31
Files: mods/thaumrust_3/hooks/src/glue/items/worn.rs

## Comments

### 2026-12-28T16:36:30Z · @hook-engineer

[hook-engineer] done: Gear with the Repair enchantment mends 1 wear for 1 vis every 40 ticks (I) or 20 ticks (II), in every inventory and armour slot, for all 19 items of the vis_repairable tag. Compiled and unit tested; not played in the game.
Files: mods/thaumrust_3/src/items/vis_repair.rs, mods/thaumrust_3/src/items/mod.rs, mods/thaumrust_3/hooks/src/glue/items/worn.rs, mods/thaumrust_3/tests/gear_data.rs
STATUS: done. HOOKS: ItemPart::inventory_tick, attached with item_part_tag to thaumrust_3:enchantable/vis_repairable -> VisRepair in glue/items/worn.rs -> when a mending is due by the player's age, draws 1 vis with glue::aura::draw_vis and takes 1 damage off the stack in its slot. No line in lib.rs is needed: glue/items/mod.rs already calls worn::register. The period rule is the arcane bore's mend_period, reused. GAPS: none. CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; hooks crate tests pass (342); make contract-check fails for the mod with 118 problems, none of them on the 13 contracts this ticket covers. SCENARIOS: none were played, that is step 8. CHOICES: the off hand mends too (1.4.7 had none; the charged wands do the same); a creative player's gear takes the vis but does not mend, as for the charged wands. That creative rule is from 1.4.7's damageItem as the wands' glue states it, I did not look it up again. TESTS from the contracts' notes: rarity, enchantability, uses, worn layers and recipes of the thaumium gear and the robes, and the 19 items of the tag (tests/gear_data.rs). ENGINE, read in horizon-client native_hooks/shared.rs: inventory_tick runs for slots 0..36, then armour head (103) to feet (100), then the off hand (-106); item_part_tag takes the tag without '#'. Not added to engine/items.md, which is already 16,140 characters, over its 16,000 limit.

## Resolution

### 2026-12-28T16:36:30Z · @conductor

Gear with the Repair enchantment mends 1 wear for 1 vis every 40 ticks (I) or 20 ticks (II), in every inventory and armour slot, for all 19 items of the vis_repairable tag. Compiled and unit tested; n

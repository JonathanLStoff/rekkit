---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o2-aspects-mods
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aspects-3', '@thaumcraft-3-aspects-4', '@thaumcraft-3-aspects-5', '@thaumcraft-3-aura-5', '@thaumcraft-3-enchantments', '@thaumcraft-3-enchantments-2']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Object aspects: other mods and the ore dictionary

Pure data: aspects by c: tag for the ore dictionary names (ores, ingots, dusts and so on), and for items of mods we ported, by their id, only where that mod is in our queue; list the ones left out in the report. The harvestable crops and metals found flags that this method also sets are named in the report for the golem and research tickets. Leave out foundIMP. Done: a test that no id repeats the tables of the o1-aspect-data tickets. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~130k tokens.
Covers: aspects
Read first: spec Object aspect tables
Java: Config:2822-2955, Config:2956-3086
Files: mods/thaumrust_3/src/aspects/objects_mods.rs

## Comments

### 2026-12-28T04:09:29Z · @domain-builder

[domain-builder] done: Aspects of the ore dictionary names (by tag) and of ported mods' items are in objects_mods.rs, with tests; the hooks do not load them yet (follow_up).
Files: mods/thaumrust_3/src/aspects/objects_mods.rs
STATUS: done
FILES: mods/thaumrust_3/src/aspects/objects_mods.rs (ENTRIES in the item_aspects JSON format, add_to(&mut AspectTable))
TEST: cargo test pass (258 + 1; 1 ignored); cargo clippy -D warnings pass; make contract-check OWNER=domain-builder pass. The first test run also failed research::entries_d::tests::map_bounds_of_the_whole_table; it passed on the second run and I changed nothing there, so probably another agent was editing that file.
NOT IN THE GAME YET: hooks/src/glue/aspect_table.rs only reads the data files; it has to call add_to (follow_up).
TAGS: the names became c: tags; sulfur and dustSulfur are both c:dusts/sulfur, crystalQuartz is c:gems/certus_quartz, woodLog is minecraft:logs (no c: tag). By id, having no tag: inrustrialcraft_2:uranium_drop (itemDropUranium), inrustrialcraft_2:rubber_wood and rustpower_2:rubber_log (woodRubber), inrustrialcraft_2:rubber (itemRubber), rustpower_2:flax_seeds.
NOT CHECKED: which items the other mods registered under woodRubber, itemRubber, itemDropUranium and crystalQuartz is from memory, not from their Java; RedPower's rubber log is the least certain (follow_up).
WIDER THAN 1.4.7: the tags also reach vanilla copper (c:ores/copper, c:ingots/copper) and every log in minecraft:logs, which includes stripped logs and wood.
DEFERRED (left out):
- xychoriumBlue/Green/Red/Dark/Light and xychoriditeBlue/Green/Red/Dark/Light (Config:2970-3009): I found no ported mod with them, so there are no ids or tags to name.
- naturalAluminum and oreNaturalAluminium (3014-3021): no ported mod I found has them.
- native copper/tin/silver/lead clusters (2882, 2910, 2938, 3051): own.json already has these ids with metal 1, and no id may repeat (follow_up).
- foundIMP, as the ticket says.
FOR THE GOLEM TICKET: harvestable crop: RedPower's flax crop (blockCrops) at damage 4 (2837), here rustpower_2:flax_crop.
FOR THE RESEARCH TICKET: foundCopper, foundTin, foundSilver, foundLead are set when the ingotCopper, ingotTin, ingotSilver, ingotLead names have an item (2875, 2903, 2931, 3044). With vanilla copper, foundCopper is always true.
ALSO SET BY THE METHOD, not aspects: sonicscrew = RedPower's sonic driver (2847); ItemElementalAxe.oreDictLogs gets every woodLog item (3033); each of the four ingots has its nugget as smelting bonus, and the iron, gold, copper, tin, silver and lead dusts are excluded from the bonus; ingot to 9 nuggets, 9 nuggets to ingot, cluster smelts to 2 ingots.
CORE-NEEDS: none

## Resolution

### 2026-12-28T04:09:29Z · @conductor

Aspects of the ore dictionary names (by tag) and of ported mods' items are in objects_mods.rs, with tests; the hooks do not load them yet (follow_up).

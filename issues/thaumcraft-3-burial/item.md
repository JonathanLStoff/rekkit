---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:og-mound-template
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-nodes', '@thaumcraft-3-nodes-2', '@tc3-gate-contracts-merged']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Burial mound: template and loot

Run `py -3 scripts/convert_mound.py --mod-id thaumrust_3 --out mods/thaumrust_3/content/data/thaumrust_3/structure/burial_mound.nbt`: a person approved this converter. Never read WorldGenMound itself. The template is 19x16x19 and must hold three chests, (9, 1, 7) with the jungle temple loot, (9, 1, 11) with the stronghold library loot and (10, 1, 9) with the mod's table, and two spawners, skeleton (4, 5, 4) and zombie (4, 5, 14). Write the mod's table chests/burial_mound: the vanilla dungeon table, plus 1 time in 20 one of the five elemental tools. Done: placing the template gives those blocks and the chest and spawner scenario passes. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~60k tokens.
Covers: burial_mound
Read first: spec Burial mound
Files: mods/thaumrust_3/content/data/thaumrust_3/structure/burial_mound.nbt, mods/thaumrust_3/content/data/thaumrust_3/loot_table/chests/burial_mound.json

## Comments

### 2026-12-28T03:35:49Z · @content-author

[content-author] done: Burial mound template generated and its chest loot table written; check-mods passes. Not played in game: the loot table needs the five elemental tools, which are not in the port yet.
Files: mods/thaumrust_3/content/data/thaumrust_3/structure/burial_mound.nbt, mods/thaumrust_3/content/data/thaumrust_3/loot_table/chests/burial_mound.json
STATUS: done. COUNTS: blocks 0, items 0, recipes 0, loot tables 1, lang keys 0, structure templates 1. CHECK: make check-mods MOD=thaumrust_3 pass. contract-check OWNER=content-author FAILS mod-wide with 192 problems; none names burial_mound, those seen are blocks and items not in the port yet, including the five elemental tools this table names. content-gen NAME=burial_mound wrote 0 files. The converter's own output shows 2446 blocks, size 19x16x19, the chests at (9,1,7) jungle_temple, (9,1,11) stronghold_library and (10,1,9) thaumrust_3:chests/burial_mound, and the skeleton (4,5,4) and zombie (4,5,14) spawners. WorldGenMound was not read. Loot table: pool 1 is a nested minecraft:loot_table entry for minecraft:chests/simple_dungeon; pool 2 is weight 95 empty and weight 1 for each tool, so 5 in 100 = 1/20, evenly. Unproven: the grep of the other mods' content data found no nested minecraft:loot_table or minecraft:empty entry, so Horizon loading them is first tested by the step 8 scenario. MISSING: none for this ticket.

## Resolution

### 2026-12-28T03:35:49Z · @conductor

Burial mound template generated and its chest loot table written; check-mods passes. Not played in game: the loot table needs the five elemental tools, which are not in the port yet.

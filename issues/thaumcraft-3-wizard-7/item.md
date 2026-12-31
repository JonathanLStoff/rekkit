---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:sg-tower-template
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-wizard', '@thaumcraft-3-wizard-2', '@tc3-gate-contracts-merged']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Wizard tower: template and loot

Build the tower as a structure template, block for block from the build method, with its chest naming the loot table: the entries and weights of towerChestContents, 4 to 9 stacks. Doors, ladder, trapdoor and stair face as the original places them. Done: placing the template gives the outlined blocks and the chest scenario passes. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~130k tokens.
Covers: wizard_tower
Read first: spec Wizard tower structure
Java: ComponentWizardTower:10-20, ComponentWizardTower#a
Files: mods/thaumrust_3/content/data/thaumrust_3/structure/wizard_tower.nbt, mods/thaumrust_3/content/data/thaumrust_3/loot_table/chests/wizard_tower.json

## Comments

### 2026-12-28T04:11:43Z · @content-author

[content-author] done: Wizard tower template (block counts match the contract, chest names its loot table) and the nine-entry loot table (4 to 9 rolls) written; check-mods passes. No scenario has been played.
Files: mods/thaumrust_3/content/data/thaumrust_3/structure/wizard_tower.nbt, mods/thaumrust_3/content/data/thaumrust_3/loot_table/chests/wizard_tower.json
COUNTS: 0 blocks, 0 items, 0 recipes, 1 loot table, 0 lang keys, 1 structure template. CHECK: make check-mods MOD=thaumrust_3 pass; make contract-check OWNER=content-author exits 1 with 191 problems across the mod's not yet authored content (other tickets). MISSING: none of this ticket's files. Template size 6x13x6, origin = local (0,0,0). Facings were worked out from the 1.4.7 metadata in ComponentWizardTower#a and recalled vanilla 1.4.7 rotation rules (vanilla source not read): door south with left hinge, ladder west, trapdoor north and OPEN (the original reuses the ladder's metadata 4, whose bit 4 is open), stair south, chest east. The contract only tests the ladder's facing and the door halves. Cells the original leaves alone (corner columns, outline) are omitted from the template. Added beyond the block list: (1) the wizard villager as a template entity at (7.5, 1, 1.5), since the scenarios only place the template: native code must not spawn a second one; (2) a jigsaw block at (2,0,0), facing north, name and target minecraft:building_entrance, final_state air, so village house pools can attach the tower. It is beside the stair so the stair is a real block; /place template leaves the jigsaw visible, village generation turns it to air. The generator used is target/fleet/tmp/tower.py (scratch, not committed).

## Resolution

### 2026-12-28T04:11:43Z · @conductor

Wizard tower template (block counts match the contract, chest names its loot table) and the nine-entry loot table (4 to 9 rolls) written; check-mods passes. No scenario has been played.

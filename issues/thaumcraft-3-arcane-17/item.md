---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be2-content-devices
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-arcane-13', '@thaumcraft-3-arcane-14', '@thaumcraft-3-textures-7', '@thaumcraft-3-textures-8', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Arcane levitator and ear: content

The levitator with its tinted inner glow, brighter while on, and the ear. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~100k tokens.
Covers: arcane_levitator, arcane_ear
Read first: spec Arcane Levitator block entity, Arcane Ear block entity
Java: BlockLifterRenderer:44-90, BlockWoodenDevice:47-81, BlockWoodenDeviceRenderer:68-120
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/arcane_levitator.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_levitator.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/arcane_levitator.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/arcane_ear.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_ear.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/arcane_ear.json

## Comments

### 2026-12-28T07:32:46Z · @content-author

[content-author] done: Arcane levitator and ear content is written and contract-clean; two looks are still wrong until the artist supplies textures: the levitator's glow is a purple placeholder, and the ear lacks its four cups and lit top.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_levitator.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_ear.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/arcane_levitator.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_levitator.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_levitator_off.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_ear.json, mods/thaumrust_3/content/data/minecraft/tags/block/mineable/axe.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done. COUNTS: 2 blocks, 2 block items, 0 new recipes (both infusion recipes already existed), 2 loot tables and 2 lang keys (already there, unchanged). CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check has no line for arcane_levitator or arcane_ear; it still exits 1 on other blocks (150 problems in the whole mod, all roles). NOT RUN: no scenario, level 1 included, was played, and nothing was looked at in game. FOR THE BUILDER: both blocks have a boolean state 'powered', default false. Levitator: set powered=true while it has redstone; false draws the glow at block light 11 (Java bb = 180), true at the world's light. Ear: set powered=true while redstoneSignal > 0; both values draw the same model until sprite 60 exists. LOOKS: the glow is a cube inset 0.05 px under the shell, tinted per face with neoforge_data colour (top 00a000, bottom ffff7e, sides aa32fc: BlockCustomOreItem.colors 4, 1, 5). The ear is a 3 px base plus an 8x8 post (BlockWoodenDeviceRenderer:77-82) with a full-cube outline. The levitator's bottom uses arcane_levitator_top; the generated model named a texture that does not exist. Resistance: ear 6.0 (b(10)), levitator 9.0 (b(15)). Template minecraft:glass, as the sibling non-opaque blocks use: it does not express the levitator's 'four sides solid, top and bottom not'. TOOLING: four java-show calls were refused by the hook as repeats although they had never run (the whole command had been rejected first). I did not repeat them; I got the same facts through java-find and line-range java-show.

## Resolution

### 2026-12-28T07:32:46Z · @conductor

Arcane levitator and ear content is written and contract-clean; two looks are still wrong until the artist supplies textures: the levitator's glow is a purple placeholder, and the ear lacks its four c

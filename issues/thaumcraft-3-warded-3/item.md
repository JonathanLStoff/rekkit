---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:be1-content-jars
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-warded', '@thaumcraft-3-warded-2', '@thaumcraft-3-textures-2', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Warded jar and brain in a jar: content

Blocks, glass jar models with jar.png and item models. The warded jar has no loot table drop of its own: its code drops the filled or empty jar. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. No recipes here: the o3-recipes-* tickets write them. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~100k tokens.
Covers: warded_jar, brain_in_a_jar
Read first: spec Warded Jar block entity, Brain in a Jar block entity
Java: BlockJar:11-49, BlockJar:126-129
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/warded_jar.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/warded_jar.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/warded_jar.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/brain_in_a_jar.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/brain_in_a_jar.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/brain_in_a_jar.json

## Comments

### 2026-12-28T14:24:55Z · @content-author

[content-author] done: Warded jar and brain in a jar: block data, ModelJar glass models on jar.png, empty loot table for the warded jar, creative tab. No contract problem is left for either block; no scenario was run.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/block/warded_jar.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/brain_in_a_jar.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/warded_jar.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/brain_in_a_jar.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/warded_jar.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done. COUNTS: 2 blocks, 2 block items, 0 recipes, 2 loot tables (warded_jar emptied, brain_in_a_jar drops itself), 2 lang keys (already there). CHECK: make check-mods MOD=thaumrust_3 pass; make contract-check has no line for these two blocks, but still exits 1 on other tickets' blocks (57 content-author problems at the last count, one of them brain_in_a_jar, since fixed). Scenarios, including level 1, were not played, and the models were not looked at in game. MISSING: none. Outline 12 high, collision 14 high (BlockJar:192-199); hardness 0.3; blast resistance 0.3 from the hardness default. Light 9 from the Java, see follow_up. Break and step sound is minecraft:glass, see follow_up. No mineable tag: glass material, no tool needed. The liquid, brain and brine are not in the static model: they need the renderer.

## Resolution

### 2026-12-28T14:24:56Z · @conductor

Warded jar and brain in a jar: block data, ModelJar glass models on jar.png, empty loot table for the warded jar, creative tab. No contract problem is left for either block; no scenario was run.

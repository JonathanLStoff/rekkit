---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be2-content-mirror
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-magic', '@thaumcraft-3-magic-2', '@thaumcraft-3-textures-6', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Magic mirror: content

A 1/16 pane on six faces with a linked state; no plain loot, since the drop carries the link; the item in two looks. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~100k tokens.
Covers: magic_mirror
Read first: spec Magic Mirror block entity
Java: BlockMirror:215-236
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/magic_mirror.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/magic_mirror.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/magic_mirror.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/magic_mirror.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/magic_mirror_linked.json

## Comments

### 2026-12-28T07:10:20Z · @content-author

[content-author] done: Magic mirror content written: 1/16 pane on six faces with a linked state, no collision, empty loot table, item in two looks. No content-author contract problems remain for it; six texture problems remain for the asset-smith.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/block/magic_mirror.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/magic_mirror.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/magic_mirror.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/magic_mirror.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/magic_mirror_linked.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/magic_mirror.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/magic_mirror_linked.json, mods/thaumrust_3/content/assets/thaumrust_3/items/magic_mirror.json
COUNTS: 1 block, 1 item (the block's), 0 recipes (exists already), 1 loot table (empty), 0 lang keys (exists already). CHECK: make check-mods MOD=thaumrust_3 pass. contract-check still fails for the mod: other tickets' content, and 6 magic_mirror texture lines owned by asset-smith. Not seen in game and no scenario run. FOR THE NATIVE TICKET: states are facing (north/east/south/west/up/down = the side clicked, default down) and linked (true/false, default false). The item shows its linked look whenever it has minecraft:custom_data, so write custom_data only on a linked mirror. The loot table is empty, so the hook must drop the mirror for every way it breaks, with or without a link. Explosion resistance is 6.0: Java b(10.0F) is 10*3/5 in 1.4.7, the same conversion as arcane_alembic. The generated blockstate rotated the pane as if it hung north; it is rewritten for a base model that hangs under a ceiling. Do not run content-gen --force on this block: it would undo the blockstate and loot table.

## Resolution

### 2026-12-28T07:10:20Z · @conductor

Magic mirror content written: 1/16 pane on six faces with a linked state, no collision, empty loot table, item in two looks. No content-author contract problems remain for it; six texture problems rem

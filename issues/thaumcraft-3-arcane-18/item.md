---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be2-content-door
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-arcane-15', '@thaumcraft-3-arcane-16', '@thaumcraft-3-textures-8', '@tc3-gate-contracts-merged']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Arcane door and nitor: content

The door as vanilla doors are laid out (halves, hinge, open), dropped by code; nitor as an empty model with light 15 and the small outline. Lang, tags and the creative tab are shared files. Done: make contract-check is clean for the shape, facing, faces and sprites of these blocks and their level 1 scenarios pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~120k tokens.
Covers: arcane_door, nitor
Read first: spec Arcane Door block entity, Nitor block entity
Java: BlockArcaneDoor:28-68
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/arcane_door.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_door.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/arcane_door.json, mods/thaumrust_3/content/assets/thaumrust_3/blockstates/nitor.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/nitor.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/nitor.json

## Comments

### 2026-12-28T07:34:13Z · @content-author

[content-author] done: Arcane door is a two-half vanilla-layout door with flat item sprite, unbreakable, no loot; nitor is an empty model with light 15, the 0.3-0.7 outline and no collision. check-mods passes; contract-check is clean for the door and still lists 6 'draws nothing' findings for nitor, which the ticket asks for. No scenario was played.
Files: mods/thaumrust_3/content/assets/thaumrust_3/blockstates/arcane_door.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_door.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_door/bottom_left.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_door/bottom_left_open.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_door/bottom_right.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_door/bottom_right_open.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_door/top_left.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_door/top_left_open.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_door/top_right.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_door/top_right_open.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/nitor.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/arcane_door.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/nitor.json, mods/thaumrust_3/content/assets/thaumrust_3/items/arcane_door.json, mods/thaumrust_3/content/assets/thaumrust_3/items/nitor.json, mods/thaumrust_3/content/data/thaumrust_3/loot_table/blocks/arcane_door.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_door.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/nitor.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json
STATUS: done. COUNTS: 2 blocks, 2 block items, 0 new recipes (both existed), 2 loot tables, 0 new lang keys (both existed). CHECK: make check-mods MOD=thaumrust_3 pass. contract-check OWNER=content-author: arcane_door nothing; nitor 6 lines 'the model draws nothing there' (see follow-up); the rest are other tickets' blocks. MISSING: none. Level 1 scenario (facing and hinge) NOT played. Choices: arcane_door uses template minecraft:iron_door for its halves, facing, hinge and shapes. Its loot table is empty because BlockArcaneDoor:317-319 drops 0 with wardedStone on; the wand code gives the item. The unused generated models/block/arcane_door.json is kept, now a door half instead of a cube. tc3-content-loose-2 lines on the arcane door item (thaumcraft-3-arcane-30) and nitor's flat sprite (thaumcraft-3-nitors) are done here.

## Resolution

### 2026-12-28T07:34:13Z · @conductor

Arcane door is a two-half vanilla-layout door with flat item sprite, unbreakable, no loot; nitor is an empty model with light 15, the 0.3-0.7 outline and no collision. check-mods passes; contract-chec

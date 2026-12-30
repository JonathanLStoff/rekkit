---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: warding::DEFINED must include the warded stones

mods/thaumrust_3/src/warding.rs:38 DEFINED is BLOCKS.split_at(3).0, without the stones. The unit test the_blocks_asked_for_are_those_the_content_defines fails now that six stones have block files, as its comment announces. Once Warded stones 2 and 3 of 3 have written the other ten, use BLOCKS in its place; asking for one that does not exist makes the engine refuse the mod. Until then the stones have no owner block entity. Belongs with thaumcraft-3-warded-14.

## Resolution

### 2026-12-28T16:02:43Z · @conductor

The same as another issue or ticket still open (tc3-entity-types, tc3-wire-4, tc3-content-loose-4, tc3-art-2, tc3-models-c, tc3-format, thaumcraft-3-hooks-7, contract-check-model, contract-check-reports).

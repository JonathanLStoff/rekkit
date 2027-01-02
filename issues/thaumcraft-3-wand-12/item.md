---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: Wand of Lightning bolts should end at an age of 3 to 8, not 2 to 4

ItemWandLightning:44 passes duration 6 (FXLightningBoltCommon:74: 6 + nextInt(6) - 3); hooks/src/glue/items/wand_draw.rs:387 uses Bolt::new with the default end age of src/render/lightning.rs:131. Low: at most about one tick. Letting Bolt take its end age would also remove the second age count in node_sparks.rs.

## Resolution

### 2026-12-29T08:53:45Z · @conductor

Taken up in tc3-fix-draw, tc3-fix-loot or tc3-recheck-b6.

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

# thaumrust_3: Wand of Lightning bolts use the original's duration

ItemWandLightning:44 passes duration 6 (end age 3 to 8, FXLightningBoltCommon:74); hooks/src/glue/items/wand_draw.rs:387 uses Bolt::new, end age 2 to 4 (src/render/lightning.rs:131). Minor.

## Resolution

### 2026-12-29T08:53:45Z · @conductor

Taken up in tc3-fix-draw, tc3-fix-loot or tc3-recheck-b6.

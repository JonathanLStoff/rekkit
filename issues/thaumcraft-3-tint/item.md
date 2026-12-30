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

# thaumrust_3: tint the infused stones' overlay in the world (src/block_tints.rs FIXED)

The model's overlay faces have tintindex 0, but FIXED in mods/thaumrust_3/src/block_tints.rs has no infused stones, so placed stones show an untinted overlay. Add one layer each: air 0xFFFFFF7E, fire 0xFFFF3C01, water 0xFF0090FF, earth 0xFF00A000, vis 0xFFAA32FC, dull 0xFFB0B0BC (BlockCustomOreItem.colors, the values the item models already have).

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-blocks-loose.

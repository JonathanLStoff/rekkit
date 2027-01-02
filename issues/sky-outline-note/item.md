---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# sky outline note: 'meta 0 inverted, meta 1 normal' is backwards

BlockSky.isInverted is meta & 1 (BlockSky.java:22-24); ItemSkyBlock creative list adds meta 0 then 1 (ItemSkyBlock.java:27-30) and the tooltip Inverted is for meta 1 (line 39). The note in features.json sky entry says the opposite: meta 0 is normal.

## Resolution

### 2026-12-30T01:16:09Z · @conductor

Corrected: meta 0 normal, 1 inverted.

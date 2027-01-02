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

# features.json entity_item_projectile: 'on ground: horizontal motion x 0.588 ...' cannot be observed

EntityItemProjectile func_70071_h_ lines 103-110: on the server a landed projectile is replaced in the same tick by a plain EntityItem with only the NBT copied (func_70109_d), so the ground friction on its motion is never seen. The attribute should say the replacement, or be marked not testable.

## Resolution

### 2026-12-30T01:25:32Z · @conductor

Kept but corrected: the friction applies once in the landing tick and the item keeps that motion (the NBT copy carries it); slipperiness replaces 0.588, it does not multiply it.

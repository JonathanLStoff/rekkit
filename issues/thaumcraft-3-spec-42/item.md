---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3 spec: leaves placed by hand never decay

The spec's 'Magical leaves' says leaves placed by the player follow the same decay rule. BlockMagicalLeavesItem:23-25 places metadata | 4 and BlockMagicalLeaves#updateTick:97 skips every leaf with bit 4. The contract B scenarios 'a leaf placed by hand stays...' follow the Java; correct the spec before the builder reads it.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).

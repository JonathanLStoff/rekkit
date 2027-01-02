---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: magical leaves decay through the block property 'decaying'

For the magical_trees.rs ticket. The leaves have a boolean 'decaying' (default false), the Java's metadata bit 8, and tick randomly only while it is true. The native code must set it on leaves within 4 blocks when a log or leaf is broken (BlockMagicalLog:34-49, BlockMagicalLeaves:249-251), then check for a log within 4 and cancel the template's own tick, which counts 7 blocks. 'persistent' from the oak_leaves template marks leaves placed by hand.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Settled since, a decision already taken (no creative tab entry, as the original), or the same as another issue.

---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Axe of the Stream does not follow greatwood into silverwood

Severity low. Owner: domain-builder, and spec-writer for the correction. Port: src/items/connected_logs.rs, LogKind::of, makes every non-vanilla log its own kind. Java: ItemElementalAxe#findBlocks, ItemElementalAxe.java:138, compares the block id only, and greatwood and silverwood logs are one block, blockMagicalLog with damage 0 and 1 (Config.java:505, 1107, 1260). The spec's correction of 2026-12-27 says they are their own kinds, which contradicts this. Fix: one LogKind for both logs and correct the spec, or record the difference as deliberate.

## Resolution

### 2026-12-28T21:43:21Z · @conductor

In tc3-haste-air / tc3-axe-shovel; guests who open doors stay as a deliberate difference (spec).

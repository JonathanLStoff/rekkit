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

# thaumrust_3 spec, Arcane Bore: say that a bore without a node first digs two free blocks

The spec says it digs only with a node in range. TileArcaneBore:456 asks for vis only on every third block, and amount 0 is always granted. A builder following the spec alone would fail the no-node scenario.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).

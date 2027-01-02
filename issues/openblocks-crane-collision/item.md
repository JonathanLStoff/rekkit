---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# openblocks crane: a collision-shape hook for the render type 0 rule

The conductor's answer 4 says a block is a full cube by its collision shape (or in minecraft:leaves); the hook list has block_state_solid_render, which is opacity. Check make hook-find TEXT=collision; if it is missing, file a horizon gap.

## Resolution

### 2026-12-29T23:09:30Z · @issuectl

Not a gap: block_state_collision.

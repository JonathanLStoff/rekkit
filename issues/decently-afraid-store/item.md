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

# thaumrust_3: contract arcane_door 'a survival player cannot break an arcane door, a creative one can' fails on the refusal it wants

ctl break answers 'timed out before the block broke' after 600 ticks, which the harness counts as an error although the door rightly stays whole. Hold the mouse instead, as the [b] scenario with the netherite pickaxe does: look-at-block, mouse left down, wait 100, mouse left up.

## Resolution

### 2026-12-29T02:22:15Z · @conductor

Done: scenarios corrected or added and played; the driver walks up to a creature and checks its aim before it clicks.

---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# sleeping bag: its two messages are never translated

openblocks.misc.sleeping_bag.no_sleep and .not_safe are our own keys with no text in the original's files. The game's own bed messages would be in every language; check what the original sends.

## Resolution

### 2026-12-31T16:33:42Z · @conductor

The bag sends the game's own block.minecraft.bed.no_sleep and .not_safe, our two keys are gone (2d07a8b23); both seen in play.

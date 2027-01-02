---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# Decide whether breaking an arcane worktable also drops the uncrafted result

Utils#dropItems drops every slot, and TileMagicWorkbench stores the shown result in slot 9 even after the screen closes. In the original, breaking a worktable with 1 log in its grid therefore gives the log and 4 planks for free: an item duplication. The contract does not assert either way.

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-craft.

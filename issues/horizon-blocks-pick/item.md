---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# horizon: a block's pick stack (ICustomPickItem getPickBlock) on the server

middle-click pick of an imaginary block must give an item with no extra uses (the original gives 10 uses: a duplication). client_pick sets the stack only on the integrated client and player_pick_item only cancels; no hook returns a block's pick stack.

## Resolution

### 2026-12-29T23:02:29Z · @issuectl

Not a gap: clone_item_stack.

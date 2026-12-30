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

# thaumrust_3: decide whether a player can plant cinderpearl on sand

BlockCustomPlantItem#a:71-74 first asks the world whether the block may be placed, then checks the soil with the item's meta (sand allowed for 3). BlockCustomPlant#d:47-50 reads the meta from the world, which is still air (0) at that point, so if the 1.4.7 placement check goes through it, sand is refused by hand. That vanilla/Forge method was not read, so this is unconfirmed. The contract tests only that a cinderpearl already there stays on sand, not hand placement.

## Resolution

### 2026-12-28T21:15:48Z · @conductor

Question goes to the review tc3-review-things.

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

# thaumrust_3 outline: blacksmith chests hold only thaumium ingots

The chest_loot attribute reads as if amber and knowledge fragments were in them too; Config#initLoot:2819 adds only the ingot (1-3, weight 10).

## Resolution

### 2026-12-28T21:15:48Z · @conductor

Question goes to the review tc3-review-things.

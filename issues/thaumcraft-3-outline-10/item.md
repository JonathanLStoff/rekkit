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

# thaumrust_3 outline: shimmerleaf and cinderpearl need light 8 or open sky to stay

BlockCustomPlant:47-50 (canBlockStay) asks for a light of 8 or open sky besides the soil, and the plant's own light of 7 is not enough. The outline has no attribute for it. Contract B has a scenario for each plant with an empty covers list; an attribute would make it a blocker.

## Resolution

### 2026-12-28T21:15:48Z · @conductor

Question goes to the review tc3-review-things.

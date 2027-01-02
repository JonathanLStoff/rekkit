---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 contract research_table: inkwell box has the wrong z

Test-smith: facts.b.model says [2,16,11,5,18,14]. ModelResearchTable:55 places it at z 3..6 and TileResearchTableRenderer:23 turns the model 180 degrees about x, so world z is 8-6..8-3: [2,16,2,5,18,5].

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-craft.

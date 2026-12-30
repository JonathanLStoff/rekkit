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

# thaumrust_3: every village may have a wizard tower, in the original only about half

Low. content-author. village_houses.json uses weight 15 and limit 1 in every village. VillageManager:23-25 rolls the limit from 0 to 1 per village (size 0), so about half of the villages can have none. Fix: roll it per village or lower the weight to match.

## Resolution

### 2026-12-28T21:49:23Z · @conductor

In tc3-tower-desert.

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

# thaumrust_3: confirm RedPower's rubber log is registered as woodRubber

objects_mods.rs gives rustpower_2:rubber_log wood 6, motion 1, tool 1 from memory of RedPower's ore dictionary names; its Java was not at assets/decompiled/RedPower2. If it is not woodRubber, take the id out.

## Resolution

### 2026-12-28T21:15:48Z · @conductor

Question goes to the review tc3-review-things.

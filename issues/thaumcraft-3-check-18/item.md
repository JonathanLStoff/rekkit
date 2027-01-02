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

# thaumrust_3: check that a golem under water does not become a drowned

Golems use the zombie template, and vanilla zombies convert under water. Not checked whether Horizon does this for a mod's type; if it does, the native golem code must stop it, as it must the other zombie behaviour (reinforcements, picking up items, spawn equipment, baby variants).

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-living.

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

# thaumrust_3: flux_goo step sound should be silent, not thaumrust_3:gore

The original asks for thaumcraft.gore but ships no such file, so there is no thaumrust_3:gore event. Check that flux_goo's sound type does not reference it and does not substitute another step sound.

## Resolution

### 2026-12-28T20:24:18Z · @conductor

Now in ticket tc3-loose-3.

---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: tin and silver research icons need a fallback when rustpower_2 is not installed

TRANSTIN and TRANSSILVER have the icons rustpower_2:tin_nugget and rustpower_2:silver_nugget. thermal_expansion also has tin and silver nuggets, so if it alone makes the metal count as found, the entry exists but its icon item does not. Whoever draws icons should pick the nugget of the installed mod.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket be1-gui-research-map (its text names this issue).

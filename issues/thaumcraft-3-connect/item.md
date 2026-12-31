---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: connect the golem screens' menu_closed, tick and stopped in hooks/src/lib.rs

Left by thaumcraft-3-golem at its token budget. Without them a golem stays paused after its screen closes, and a colour, amount or target click is saved but not shown. The exact lines are in the report's notes; screens.md needs its notes too.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

Done since, or the same as another issue or ticket (tc3-content-loose-2, tc3-models-a, tc3-models-b, tc3-fixes-a).

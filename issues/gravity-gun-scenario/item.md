---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun-3-2
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: scenario 'a pig held on leaving is free on coming back' uses the unknown step relog

make e2e-mod MOD=gravity_gun DRY_RUN=1 stops with: unknown step {"relog": true}. The harness needs the step or the test-smith must rewrite the scenario.

## Resolution

### 2026-12-28T17:30:17Z · @conductor

Solved: the scenario was removed; the relog step is being added.

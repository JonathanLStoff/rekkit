---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-2-scaffold
---

# rustbm: turret hp cannot be set by data merge

data merge block {hp:15.0f} is accepted, yet data get hp reads 100 right after. The railgun hp save/load check cannot be made until the merge reaches the live block entity or a damage step is used. Scenario: 'railgun: a reload in mid-charge...' reads hp.

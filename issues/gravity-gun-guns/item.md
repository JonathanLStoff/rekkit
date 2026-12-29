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

# gravity_gun: the guns are in the mod's own creative tab, not Tools and Utilities

Ticket and spec 'Gun items' (CommonProxy#initModPart, tab tj.i) put them in Tools and Utilities. content-gen writes data/gravity_gun/horizon/creative_tab/gravity_gun.json with the title 'Gravity Gun'. Decide whether a tab per mod is intended, or whether Horizon can add to a vanilla tab.

## Resolution

### 2026-12-28T17:30:15Z · @conductor

Decided: the mod keeps its own creative tab, as every port does and as the harness checks; not a defect.

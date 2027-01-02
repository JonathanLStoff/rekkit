---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun-2-2
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: e2e dry run fails until the gun items exist (creative tab names gravity_gun:gravity_gun)

make e2e-mod MOD=gravity_gun DRY_RUN=1 stops at data/gravity_gun/horizon/creative_tab/gravity_gun.json, so no contract scenario is checked by the dry run. Run it again once the items are registered.

## Resolution

### 2026-12-28T18:22:17Z · @conductor

The gun items exist; the dry run and check-mods COMPLETE=1 pass.

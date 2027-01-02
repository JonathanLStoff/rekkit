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

# gravity_gun: e2e dry run fails until the items part exists

make e2e-mod MOD=gravity_gun DRY_RUN=1 stops on data/gravity_gun/horizon/creative_tab/gravity_gun.json: gravity_gun:gravity_gun is not one of this mod's items. Run it again once the items part has landed; it should then plan these scenarios.

## Resolution

### 2026-12-28T18:22:16Z · @conductor

The gun items exist; the dry run and check-mods COMPLETE=1 pass.

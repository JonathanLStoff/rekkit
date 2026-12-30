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

# gravity_gun: e2e dry-run fails until the gun items are declared

The creative tab file already lists gravity_gun:gravity_gun but the mod has no such item, so `make e2e-mod MOD=gravity_gun DRY_RUN=1` stops there and checks nothing after it. The content-author's item ticket should fix it.

## Resolution

### 2026-12-28T18:22:16Z · @conductor

The gun items exist; the dry run and check-mods COMPLETE=1 pass.

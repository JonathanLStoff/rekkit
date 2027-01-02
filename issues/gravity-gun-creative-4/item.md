---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun-5
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: creative tab lists gravity_gun:gravity_gun, which check-mods does not find among the mod's items

make check-mods MOD=gravity_gun COMPLETE=1 fails on data/gravity_gun/horizon/creative_tab/gravity_gun.json. I did not look into the cause; the item may simply not be registered yet by its own ticket. Rerun the check once the items exist, as later asset gaps may be hidden behind this error.

## Resolution

### 2026-12-28T18:22:17Z · @conductor

The gun items exist; the dry run and check-mods COMPLETE=1 pass.

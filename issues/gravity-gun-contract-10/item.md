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

# gravity_gun: contract check cannot find gravigun/items.png for the two gun icons

make check-mods MOD=gravity_gun COMPLETE=1 and make contract-check MOD=gravity_gun fail for gravity_gun:gravity_gun and gravity_gun:supercharged_gravity_gun: '[contract -> content-author] icon: no gravigun/items.png in the archives of asset-map.json'. But make extract-jar on asset-map.json's source_jar (assets/direwolf20/mods/GravityGun1.4.7v2.zip) succeeds, and gravigun/items.png is in assets/extracted/gravity_gun. Cause not found: possibly how the check looks up the sheet or the archive. Not checked whether it failed before this ticket.

## Resolution

### 2026-12-28T18:21:34Z · @conductor

asset-map.json names source_archives now; check-mods COMPLETE=1 passes.

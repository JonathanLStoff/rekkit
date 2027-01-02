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

make check-mods MOD=gravity_gun COMPLETE=1 fails on data/gravity_gun/horizon/creative_tab/gravity_gun.json. A search of mods/gravity_gun for supercharged_gravity_gun finds only the asset map, the e2e actions, the creative tab, and the items/ and models/ assets: no item registration. Probably the items are not registered yet; outside asset-smith's paths.

## Resolution

### 2026-12-28T18:22:17Z · @conductor

The gun items exist; the dry run and check-mods COMPLETE=1 pass.

---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-3-2
---

# horizon: vanilla projectiles hit a mod's general entity for balkons_weaponmod

Needed for: cannon and training dummy taking arrows. Missing: projectile_targets lists no general entity, so arrows fly through and projectile_impact never names one. Proposed: pickable general entities in projectile_targets. Workaround: none.

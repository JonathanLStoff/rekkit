---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-2-2
---

# spec: bolt start damage is 16 or 17 by hand, about 18 to 23 from a dispenser

balkons_weaponmod.md, Crossbow bolt entity, damage line (about 352), and the bead's 'up to 20': damage is ceil(4 x real speed) and the spread changes the speed too, as the direction is not normalised again.

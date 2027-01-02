---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: balkons-weaponmod-3-2
---

# Balkon's WeaponMod: correct the spec's cannon model drawing line

planning/mods/balkons_weaponmod.md 'Cannon model' says 'y - 0.4, turned 180 - yaw'. WM_RenderCannon also scales by -1,-1,1 and turns 180 about x (another half turn about y), and y counts from 0.5 (cannon) or 0.41 (dummy) above the foot.

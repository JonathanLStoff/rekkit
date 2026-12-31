---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-2-2
---

# balkons_weaponmod spec: golden flail pushes by 0.2 in the hand, the other flails push as usual

WM_ItemWeaponMod adds 0.2 for gold before it tests for 0; the sections 'Flail item' and 'Melee: hits, wear and blocking' say otherwise.

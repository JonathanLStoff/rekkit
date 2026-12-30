---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-3-2
---

# balkons_weaponmod: blasts drop 3 in 10 of the broken blocks

Spec 'Mod explosion'. The engine drops 1 in radius (1 in 2 for dynamite). A can_drop_from_explosion hook limited to this mod's own blasts could correct it, if the user wants the exact rate.

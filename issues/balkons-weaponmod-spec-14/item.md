---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-2-2
---

# balkons_weaponmod: spec 'Weapon knockback' leaves out the cap on the upward push

It says a sprinting player adds 0.25 * k up first, then 0.4 up. In WM_PhysHelper#knockBack the upward speed is then capped at 0.4, so sprinting adds nothing upward. Add: 'then the upward speed is capped at 0.4, sprinting included'.

---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-2-2
---

# spec: a bullet's highest damage is 24, not 25

balkons_weaponmod.md, Musket bullet entity, damage line (about 336), and the bead's '24 or 25': the air counter goes up before the hit test, so the first tick already counts 1.

---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-3-2
---

# balkons_weaponmod: play dynamite in the game

Never run: that level.explode from an entity's own tick hurts the cannon and dummy through explosion_detonate, 11 to 17 dirt blocks break, the stick is drawn from entity/dynamite, the fuse survives a reload. Needs the item or the dispenser hook first.

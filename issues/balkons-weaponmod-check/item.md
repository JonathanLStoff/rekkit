---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-3-2
---

# balkons_weaponmod: check the sound names against Horizon

The names are unchecked. src/hits.rs plays entity.generic.hurt where the spec says entity.player.hurt.

---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-2-2
---

# balkons_weaponmod: spec's reload times count 4 ticks too many a step

Line 545: the click delay runs during the step (vanilla, from memory): about 41, 21 and 11 ticks, not 48, 24 and 14.

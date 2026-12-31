---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-2-2
---

# balkons_weaponmod spec, thrown knife (lines 376-382): 'until it has first touched ground' is incomplete

Water in flight ends the spin too; an entity hit or a bounce does not. The flag is saved but read back under a misspelt name, so it is lost on a reload.

---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-2-2
---

# balkons_weaponmod spec, flail 'no time limit' (lines 383-391) is wrong

A ball lying in a block counts ticks that are never reset and dies at 200 counted (about 400 lying). Outline and contracts leave this out: a person or the spec-writer decides.

---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: ccsensors-5-extract
---

# contract-check compares ccrustsensors' own block art with the original's pixels

12 faces recorded as generated in asset-map.json fail 'is not sprite N', while 16 other mods with generated art pass; someone who may read scripts/contract_check.py must find the difference. Recheck after the item icons land.

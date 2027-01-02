---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun-5
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: check-mods says gravigun/items.png is not in the archives, but it is

check-mods COMPLETE=1 reports 'icon: no gravigun/items.png in the archives of asset-map.json' for gravity_gun and supercharged_gravity_gun (contract -> content-author), yet make extract-jar extracts gravigun/items.png from the source_jar asset-map.json names. Cause not found; the message comes from scripts/contract_check.py:635, when the original sprite lookup returns nothing. contract-check OWNER=asset-smith does not show it. This ticket did not change source_jar or the slices; not checked whether the error was there before it.

## Resolution

### 2026-12-28T18:21:33Z · @conductor

asset-map.json names source_archives now; check-mods COMPLETE=1 passes.

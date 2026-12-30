---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: contract-check cannot find the original sheets (asset-map.json archives)

Blocks the faces check of these five candles too (30 lines). File: mods/thaumrust_3/asset-map.json or the checker; cause not established. Already reported by thaumcraft-3-candles-7; do not open twice.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

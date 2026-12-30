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

74 face lines say "no <sheet> in the archives of asset-map.json", 36 on these six candles, others on e.g. arcane_bellows (bellows.png). ss_core.png is in assets/direwolf20/mods/Thaumcraft.zip. Cause not established; asset-map.json has no archive key. File: mods/thaumrust_3/asset-map.json or the checker.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

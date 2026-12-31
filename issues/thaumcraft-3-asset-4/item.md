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

# thaumrust_3: asset-map.json names no source archive, so sprite checks cannot run

mods/thaumrust_3/asset-map.json (not a content-author file) has no archive entry before its slices. contract-check reports 186 'no <sheet> in the archives of asset-map.json' problems across the mod, including the five golem cores. Add the original Thaumcraft 3 archive, then rerun contract-check to verify the sprites.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

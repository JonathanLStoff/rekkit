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

# thaumrust_3: contract-check cannot find the original sheets (asset-map.json)

contract-check reports 'no thaumcraft/resources/ss_core.png in the archives of asset-map.json' for iron_arcane_key, gold_arcane_key and magic_hand_mirror; 196 of the 328 content-author problems are of this 'in the archives of asset-map.json' kind. Until the archive is named in asset-map.json or present on this machine (cause not established), no such sprite is verified. Rerun contract-check for these three items afterwards. asset-map.json is not content-author's file.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

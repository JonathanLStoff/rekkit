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

# thaumrust_3: contract-check finds no thaumcraft/resources/ss_core.png in the archives of asset-map.json

Reported for the icon of all eight placers and of magic_hand_mirror (content-author), so their sprites are not compared with the original. Whether the map or the local archives are wrong was not looked into.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

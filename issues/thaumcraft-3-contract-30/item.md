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

# thaumrust_3: contract-check cannot find thaumcraft/resources/ss_core.png in the archives of asset-map.json

114 contract-check lines report it, including the five elemental tools and the finished wands, so no core sprite is compared with the original. The five tool PNGs exist under textures/item. I did not find out whether the archive is absent on this machine or the path is wrong.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

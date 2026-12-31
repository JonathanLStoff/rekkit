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

# thaumrust_3: contract-check cannot find thaumcraft/resources/ss_core.png for the 5 golem cores and 7 accessories

make contract-check reports 'icon: no thaumcraft/resources/ss_core.png in the archives of asset-map.json' for all 12 items. Either the asset map lacks the archive, it is absent on this machine, or the contract's icon path is wrong; cause not investigated. The item tickets own this, not the recipes.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

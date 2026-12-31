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

# axe_of_the_stream: contract-check cannot find the icon's source sheet

make contract-check says 'icon: no thaumcraft/resources/ss_core.png in the archives of asset-map.json' (owner content-author), so the axe's contract is not clean. I did not look into the cause: a missing local archive or a wrong path in the asset map.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

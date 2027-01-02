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

# thaumrust_3: contract-check cannot find thaumcraft/resources/ss_core.png in the asset-map archives

make contract-check OWNER=content-author reports 'icon: no thaumcraft/resources/ss_core.png in the archives of asset-map.json' for every golem placer, core and accessory; bellows.png and Bore.png fail the same way. Either the archive is missing on this machine or the path in the contracts or asset-map.json is wrong; not looked into.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

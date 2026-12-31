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

# thaumrust_3: contract-check cannot find the original's sheets in the asset-map archives

193 content-author lines say a sheet is not in the archives of asset-map.json (e.g. ss_core.png for the golem placers), so icon checks verify nothing. asset-map.json has source_jar assets/direwolf20/mods/Thaumcraft.zip and that file exists; the cause was not found. Files: mods/thaumrust_3/asset-map.json or the contract-check script.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

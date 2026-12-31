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

# thaumrust_3: asset-map.json has no source_archives, so no ss_core icon can be checked

contract-check reports 'no thaumcraft/resources/ss_core.png in the archives of asset-map.json' on 147 lines, these four items among them. mods/thermal_expansion/asset-map.json has a source_archives key; mods/thaumrust_3/asset-map.json has none. The likely fix is to add it naming assets/direwolf20/mods/Thaumcraft.zip (the file exists; I could not list its contents). The file is not the content-author's.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

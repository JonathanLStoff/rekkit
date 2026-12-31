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

# thaumrust_3: asset-map.json archive key keeps contract-check from finding the original sheets

109 entries report 'icon: no thaumcraft/resources/ss_core.png in the archives of asset-map.json', yet the sheet is in assets/direwolf20/mods/Thaumcraft.zip. asset-map.json names that zip as "source_jar"; railcraft's map uses "source_archives": [..]. Probable cause, not tested: the file belongs to another role.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

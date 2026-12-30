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

# thaumrust_3: asset-map.json gives contract-check no original archive to read

contract-check reports 'no thaumcraft/resources/ss_world.png (or ss_core.png) in the archives of asset-map.json' for every item in the port that has a sheet sprite, so no icon is verified. The sheets are in assets/direwolf20/mods/Thaumcraft.zip. mods/thaumrust_3/asset-map.json has no archive entry; it belongs to the asset-smith.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

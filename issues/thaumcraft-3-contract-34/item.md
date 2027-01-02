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

# thaumrust_3: contract-check cannot find ss_core.png and ss_world.png in the asset-map archives (30 icons)

Every icon cut from these sheets reports 'icon: no thaumcraft/resources/ss_core.png in the archives of asset-map.json' (24, and 6 for ss_world.png), so no such sprite is verified, including these three. I did not find out whether the archive is missing on this machine or the map names the wrong one.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

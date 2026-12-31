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

# thaumrust_3: contract-check finds none of the original sprites in the archives of asset-map.json

246 'no <sprite> in the archives' findings (ss_core.png, ss_world.png, crystal.png, Bore.png, ...) block a clean contract-check for finished blocks and items, and mean their sprites are not compared. asset-map.json:3017 names assets/direwolf20/mods/Thaumcraft.zip, which exists. Cause not looked into.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

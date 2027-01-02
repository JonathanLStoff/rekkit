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

# thaumrust_3: contract-check cannot find the original sprite sheets (209 icon problems)

'no thaumcraft/resources/ss_core.png in the archives of asset-map.json', also ss_world.png, Bore.png, bellows.png, chesthungry.png, worktable.png. The source_jar assets/direwolf20/mods/Thaumcraft.zip is present (4.9 MB). Cause not found: check the paths inside the zip and which asset-map key the checker reads. Until fixed no item's sprite is verified and no ticket's contract-check can be clean.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

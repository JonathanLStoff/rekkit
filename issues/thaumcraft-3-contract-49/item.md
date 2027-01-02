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

# thaumrust_3: contract-check cannot find original textures in the archives of asset-map.json

276 lines mod-wide, including all six crystal clusters, say the face texture is not in the archives of asset-map.json. asset-map.json maps thaumcraft/resources/crystal.png and names source_jar assets/direwolf20/mods/Thaumcraft.zip, which exists on disk. Cause not established: I could not list the zip. Check whether the entry path differs inside the zip or the checker does not read source_jar.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

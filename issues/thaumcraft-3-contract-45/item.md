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

# thaumrust_3: contract-check cannot find the original sprite sheets in the asset-map archives

228 lines mod-wide say 'no thaumcraft/resources/<sheet>.png in the archives of asset-map.json' (ss_core 153, ss_world 45, Bore 12, bellows 6, chesthungry 6, worktable 6). For ss_core.png and ss_world.png the file is in assets/direwolf20/mods/Thaumcraft.zip, which mods/thaumrust_3/asset-map.json names as source_jar. Cause not found: either the asset map's archive field or the checker's lookup. Until fixed, no sprite in this mod is verified by the check, and the shards cannot be contract-clean.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

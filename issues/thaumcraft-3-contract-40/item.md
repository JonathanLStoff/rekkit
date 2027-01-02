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

# thaumrust_3: contract-check cannot find the original sheets in the archives of asset-map.json

It reports 'no thaumcraft/resources/ss_core.png (bellows.png, Bore.png, worktable.png...) in the archives' for many blocks and items although assets/direwolf20/mods/Thaumcraft.zip exists and the decompiled folder has the sheets. Its sprite comparison therefore does not run for them. Cause not investigated.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

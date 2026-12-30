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

# thaumrust_3: contract-check cannot find the original sheets through asset-map.json, so sprites are unverified

It reports 'no thaumcraft/resources/ss_world.png in the archives of asset-map.json' for these four items, and the same for ss_core.png, Bore.png and bellows.png on other entries. asset-map.json:2156 has source_jar assets/direwolf20/mods/Thaumcraft.zip and that file exists here; the cause was not determined (listing the zip needed approval). Compare the paths in the zip and how the check reads source_jar, then rerun for these items.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

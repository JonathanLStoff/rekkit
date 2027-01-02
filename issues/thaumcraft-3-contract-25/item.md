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

# thaumrust_3: contract-check cannot find bellows.png and ss_core.png through asset-map.json

It says no archive of asset-map.json has them, although source_jar assets/direwolf20/mods/Thaumcraft.zip exists on disk. Same problem as issue asset-map-json (closed into tc3-content-loose-ends). Until fixed, the faces of both blocks are unverified.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

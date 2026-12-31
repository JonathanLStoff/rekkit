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

# thaumrust_3: contract-check cannot find ss_core.png and ss_world.png in the asset-map.json archives

Most of the 327 content-author problems, including the icon of all 7 items of this ticket, are 'no thaumcraft/resources/ss_core.png (or ss_world.png) in the archives of asset-map.json'. Not investigated: the archive may be absent on this machine, or the archive list or contract path may be wrong. Until fixed, sprites cannot be checked against the original.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

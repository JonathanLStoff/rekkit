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

# thaumrust_3: contract-check cannot find thaumcraft/resources/ss_core.png

It reports 'icon: no thaumcraft/resources/ss_core.png in the archives of asset-map.json' for these three items and also golem_top_hat and golem_fez, so their sprites are not checked. The sheet exists at assets/extracted/thaumrust_3/thaumcraft/resources/ss_core.png. Cause not established: the original archive may be missing on this machine, or asset-map.json may not name it.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.

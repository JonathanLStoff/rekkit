---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: nether-ores-1
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: settle the mod id: the bead and files say rusty_nether_ores, the new id is rusty_nether_ores

The spec uses rusty_nether_ores: for registry ids, while planning/mods/rusty_nether_ores.* and the features file's mod field use rusty_nether_ores, which the fleet commands look up. The Scaffold ticket needs one answer for mods/<folder> and the namespace.

## Resolution

### 2026-12-28T01:49:39Z · @conductor

Built as rusty_nether_ores; make rename-mod applies rusty_nether_ores (spec section 9).

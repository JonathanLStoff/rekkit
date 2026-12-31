---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Hoe of Growth must call the shared sapling growth

glue::blocks::magical_saplings::{grow_greatwood, grow_silverwood}(host, level, pos) -> bool are ready, but nothing calls them outside the module yet (ItemElementalHoe:57-72, 20 and 150 durability). grow_silverwood uses the aura of the level the host is in.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

In the ticket it-tool-hoe.

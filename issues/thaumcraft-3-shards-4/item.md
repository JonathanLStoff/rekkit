---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-5
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: shards and wisp essence are not tinted

No item definition of a shard or of wisp_essence has a tint, so all six shards show the same white greyscale sprite (#178) and wisp essence is grey (#179). The spec tints shards by BlockCustomOreItem.colors[meta + 1] and wisp essence by its aspect. Content-author's files.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-wire-2.

---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-8
closed: 2026-12-28
---

# oxidized_shards: the drawn run tmp/qa/d1.log has failures outside this ticket

Seen in the log, not investigated: crafting scenarios find menu slots empty, 'soul sand smelts into vile dust ...' reads xp 20793 where 0 is expected, and the tooltip photos of the untyped shard differ from what is wanted.

## Resolution

### 2026-12-29T02:42:20Z · @issuectl

All causes found: the harness's empty-slot check, the experience pattern, the transparent tooltip colour. The scenarios pass in d2 and d3.

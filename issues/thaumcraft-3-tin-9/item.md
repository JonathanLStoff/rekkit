---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the tin, silver and lead native clusters stand far from the copper one in the creative tab

ItemNugget#a:20-44 adds them right after copper. content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json has copper at line 57 and tin, silver and lead at 947-949, after the wisp essences. Move the three lines after native_copper_cluster; they only show when the metal is there. Content file, so not changed here.

## Resolution

### 2026-12-28T23:29:10Z · @conductor

In tc3-queues, tc3-odd-ends, tc3-tab-order or tc3-review-rest (2026-12-28), or already done.

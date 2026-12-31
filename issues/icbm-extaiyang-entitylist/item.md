---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: achingly-humdrum-wall
closed: 2026-12-28
---

# rustbm: ExTaiYang entityList.addAll inside the x loop duplicates lifted blocks

ExTaiYang.doBaoZha line 70 re-adds the accumulated gravity blocks on each x iteration; the port must add once (spec quirk noted).

## Resolution

### 2026-12-28T08:14:50Z · @issuectl

Fixed in the port (dupe / crash rule); in the blast tickets' brief.

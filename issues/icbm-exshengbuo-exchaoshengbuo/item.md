---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: achingly-humdrum-wall
closed: 2026-12-28
---

# rustbm: ExShengBuo and ExChaoShengBuo cast the explosive block tile entity to TZhaDan without a null check

A removed or replaced explosive block would throw in the Java; the port must decide whether to keep the crash or guard it.

## Resolution

### 2026-12-28T08:14:50Z · @issuectl

Fixed in the port (dupe / crash rule); in the blast tickets' brief.

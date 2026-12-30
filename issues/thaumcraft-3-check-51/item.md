---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: check whether a flux event's wisp makes its living sound when it appears

AuraManager.java:874 calls wisp.aO() before spawning it; wisp.rs:224-233 plays nothing. First confirm that aO is playLivingSound in 1.4.7.

## Resolution

### 2026-12-29T07:30:52Z · @conductor

Taken up in the tc3-late-* and tc3-recheck-a2/a3/b2/b3 tickets.

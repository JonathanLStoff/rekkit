---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun worktree has no assets/ folder

The decompiled Java and the archive are only in D:/Programming/rekkit/assets; java-show with the relative path fails in the worktree, so briefs and asset tickets there may lack the Java and art. Check before dispatching.

## Resolution

### 2026-12-28T15:22:56Z · @conductor

Checked: make java-outline and make java-show with the relative path assets/decompiled/... work from the worktree (scripts/checkout.py finds the main checkout). Only opening the path directly fails.

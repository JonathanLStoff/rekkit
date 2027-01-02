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

# thaumrust_3: golem placer items must call golems::body::spawn_golem

spawn_golem has no caller yet, so every golem scenario that starts with a placer cannot run. Skip if the placer ticket already covers it.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket it-golem-placer (its text names this issue).

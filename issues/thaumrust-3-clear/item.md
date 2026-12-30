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

# thaumrust_3: clear the HITS maps of the zombies and the firebat when the mob leaves or the server stops

Minor. zombies.rs:80 and mobs/firebat.rs:151 keep the entry of a mob that was hit and gone before its next tick; wisp::gone shows the pattern.

## Resolution

### 2026-12-29T19:58:09Z · @conductor

Same as tc3-fix-hard, which fixes it.

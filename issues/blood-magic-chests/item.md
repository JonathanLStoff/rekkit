---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_rust: chests/demon_village.json uses `function`, which loot.rs ignores

set_count is read by `type` under `modifier`; the stack counts are probably always 1. Check how village.rs rolls it.

---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: nether-ores-3-2
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: settings.rs still needs allow(dead_code) for HELLFISH_HEALTH

Only a test in hellfish.rs reads HELLFISH_HEALTH (the game takes it from entity_type/hellfish.json). Move it into that test or mark it cfg(test), then drop the file-wide allow and its out of date comment.

## Resolution

### 2026-12-28T01:49:39Z · @conductor

No dead_code allow is left.

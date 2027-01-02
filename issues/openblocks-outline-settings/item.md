---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# openblocks outline: the settings table has 90 rows and 86 keys, not 91 and 87

Counted from the table in planning/mods/openblocks.parts/base.md and from the @ConfigProperty fields of Config.java; both give 90, less 4 turtle keys. The test asserts 86 plus the 2 port-only keys.

## Resolution

### 2026-12-30T02:49:03Z · @conductor

The page is corrected: 90 rows, 86 keys.

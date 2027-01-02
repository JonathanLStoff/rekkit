---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 spec: say whether generate <x> <z> takes block or chunk positions

The spec says "the chunk there"; the scenario uses block positions (67208 16008). lk-test-commands must build the same.

## Resolution

### 2026-12-28T23:29:31Z · @conductor

Checked 2026-12-28: features.json says 300 ticks, the wand test uses nine logs, the spec says block position.

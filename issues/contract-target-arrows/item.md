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

# contract target: arrows are read after the strength has gone

The harness's `wait 4` lasts 9 ticks and more, the strength 10. With `tick freeze` and `tick step` they pass.

## Resolution

### 2026-12-30T04:54:22Z · @conductor

Read with exact ticks in a frozen game; all arrow scenarios pass (rs2).

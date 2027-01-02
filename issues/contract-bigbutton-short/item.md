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

# contract bigbutton: short presses are over before they are read

Slot of 8 items = 8 ticks, but the harness waits 5 ticks after each `interact` and more around each `wait`, so the wire reads 0 again. Use `tick freeze`, `tick step`, `tick unfreeze` around the press, or a stack of 64 and a range.

## Resolution

### 2026-12-30T04:54:22Z · @conductor

The press is read in a frozen game with exact ticks; passes (rs1).
